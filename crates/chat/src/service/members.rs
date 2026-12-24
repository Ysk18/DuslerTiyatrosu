//! Members, room roles, removals and invite codes (FR-11.3–FR-11.6).

use std::net::IpAddr;

use kernel::{Actor, AppError, DomainEvent, RoomId, UserId};

use super::{
    ChatService, MemberLeftFrame, RoomChangedFrame, commit_leave, parse_kind, parse_role, push,
};
use crate::domain::{
    self, ACTIVE_INVITES_PER_ROOM, EARLIER_INVITE_DAYS, EARLIER_INVITES_MAX, EarlierInvite,
    INVITE_CODE_LEN, INVITE_VALID_DAYS, Invite, InviteEnd, Member, Membership, REMOVALS_PAGE,
    Removal, RoomKind, RoomRole,
};
use crate::store;

impl ChatService {
    /// The members of `room` with their roles, longest-standing first, for a member's member
    /// list (FR-11.16).
    pub async fn member_list(&self, actor: &Actor, room: RoomId) -> Result<Vec<Member>, AppError> {
        self.ensure_member(actor.id, room).await?;
        store::members_with_roles_and_dates(&self.db, room.0)
            .await?
            .into_iter()
            .map(|(user, role, joined_at)| {
                Ok(Member {
                    user: UserId(user),
                    role: parse_role(&role)?,
                    joined_at,
                })
            })
            .collect()
    }

    /// The owner or a room moderator removes `target` from `room` (FR-11.5). The owner cannot be
    /// removed, and a room moderator cannot remove another room moderator. The removed user
    /// cannot join again until the removal is lifted, and stops receiving the room at once.
    pub async fn remove_member(
        &self,
        actor: &Actor,
        room: RoomId,
        target: UserId,
    ) -> Result<(), AppError> {
        if target == actor.id {
            return Err(AppError::Validation(
                "Leave the room instead of removing yourself.".into(),
            ));
        }
        // Read before the transaction: never ask another area while holding the room lock. A
        // conversation hidden by a block is `NotFound` like on every other call (SEC-CHAT-08).
        self.ensure_member(actor.id, room).await?;
        let names = self.identity.usernames(&[actor.id]).await?;
        let mut tx = self.db.begin().await?;
        let actor_role = self.locked_role(&mut tx, room, actor.id).await?;
        if !actor_role.can_moderate() {
            return Err(AppError::Forbidden);
        }
        let target_role = match store::role_of(&mut *tx, room.0, target.0).await? {
            Some(role) => parse_role(&role)?,
            None => return Err(AppError::NotFound),
        };
        // The owner cannot be removed; a room moderator cannot remove another one (FR-11.5).
        let allowed = !matches!(
            (actor_role, target_role),
            (_, RoomRole::Owner) | (RoomRole::Moderator, RoomRole::Moderator)
        );
        if !allowed {
            return Err(AppError::Forbidden);
        }
        store::delete_member(&mut *tx, room.0, target.0).await?;
        let name = names.get(&actor.id).map(String::as_str);
        store::insert_removal(&mut *tx, room.0, target.0, actor.id.0, name).await?;
        let (hub, events) = (self.hub.clone(), self.events.clone());
        commit_leave(tx, self.hub.clone(), target, room, move || {
            // Told first, so the removed user's own sockets hear it too (design D17).
            push(
                &hub,
                room,
                "chat.member_left",
                &MemberLeftFrame {
                    room,
                    user: target,
                    owner: None,
                },
            );
            hub.leave_room(target, room);
            events.publish(DomainEvent::RoomMemberRemoved { room, user: target });
        })
        .await
    }

    /// The users removed from `room`, for the owner and the room moderators, newest first in
    /// pages of 50 (`page` 0 is the first; design D13), each with who removed them
    /// (BG-CHAT-07).
    pub async fn removed_users(
        &self,
        actor: &Actor,
        room: RoomId,
        page: u32,
    ) -> Result<Vec<Removal>, AppError> {
        self.require_moderator(actor, room).await?;
        let rows = store::removals(
            &self.db,
            room.0,
            REMOVALS_PAGE,
            i64::from(page) * REMOVALS_PAGE,
        )
        .await?;
        Ok(rows
            .into_iter()
            .map(|(user, removed_at, removed_by, removed_by_name)| Removal {
                user: UserId(user),
                removed_at,
                removed_by: removed_by.map(UserId),
                removed_by_name,
            })
            .collect())
    }

    /// The invite codes of `room` that no longer work, revoked or expired within the last 30
    /// days, newest first, at most 20 (BG-CHAT-08). Owner and room moderators.
    pub async fn earlier_invites(
        &self,
        actor: &Actor,
        room: RoomId,
    ) -> Result<Vec<EarlierInvite>, AppError> {
        self.require_moderator(actor, room).await?;
        let rows =
            store::earlier_invites(&self.db, room.0, EARLIER_INVITE_DAYS, EARLIER_INVITES_MAX)
                .await?;
        Ok(rows
            .into_iter()
            .map(|(code, revoked, ended_at)| EarlierInvite {
                code,
                room,
                ended: if revoked {
                    InviteEnd::Revoked
                } else {
                    InviteEnd::Expired
                },
                ended_at,
            })
            .collect())
    }

    /// The owner or a room moderator lets `target` join `room` again (FR-11.5). Lifting a
    /// removal that does not exist is `Ok`.
    pub async fn lift_removal(
        &self,
        actor: &Actor,
        room: RoomId,
        target: UserId,
    ) -> Result<(), AppError> {
        self.require_moderator(actor, room).await?;
        store::delete_removal(&self.db, room.0, target.0).await?;
        Ok(())
    }

    /// The owner appoints `target` as a room moderator or dismisses them (FR-11.6), at most 30
    /// times an hour (#466: a change tells every member with the room open). Ownership is not
    /// given away this way: it passes only when the owner leaves (FR-11.7).
    pub async fn set_room_role(
        &self,
        actor: &Actor,
        room: RoomId,
        target: UserId,
        role: RoomRole,
    ) -> Result<(), AppError> {
        self.limits.room_roles.check(&actor.id.to_string())?;
        if role == RoomRole::Owner {
            return Err(AppError::Validation(
                "The owner role passes only when the owner leaves.".into(),
            ));
        }
        // A conversation hidden by a block is `NotFound` like on every other call
        // (SEC-CHAT-08); asked before the room lock is taken.
        self.ensure_member(actor.id, room).await?;
        let mut tx = self.db.begin().await?;
        if self.locked_role(&mut tx, room, actor.id).await? != RoomRole::Owner {
            return Err(AppError::Forbidden);
        }
        if target == actor.id {
            return Err(AppError::Validation(
                "The owner keeps the owner role.".into(),
            ));
        }
        let current = match store::role_of(&mut *tx, room.0, target.0).await? {
            Some(current) => parse_role(&current)?,
            None => return Err(AppError::NotFound),
        };
        if current == role {
            return Ok(());
        }
        store::set_role(&mut *tx, room.0, target.0, role.as_str()).await?;
        tx.commit().await?;

        self.push(room, "chat.room_changed", &RoomChangedFrame { room });
        if role == RoomRole::Moderator {
            self.events
                .publish(DomainEvent::RoomModeratorAppointed { room, user: target });
        }
        Ok(())
    }

    /// The owner or a room moderator of a private room creates an invite code, valid for 7
    /// days (FR-11.3). At most 20 codes a day per user (design D12).
    pub async fn create_invite(&self, actor: &Actor, room: RoomId) -> Result<Invite, AppError> {
        self.limits.create_invite.check(&actor.id.to_string())?;
        let membership = self.require_moderator(actor, room).await?;
        if membership.kind != RoomKind::Private {
            return Err(AppError::Validation(
                "Only private rooms have invite codes.".into(),
            ));
        }
        // 40 random bits: a collision is rare, a second one practically impossible.
        // The room lock makes the count and the insert one step (design D13).
        let mut tx = self.db.begin().await?;
        store::lock_room(&mut *tx, room.0).await?;
        if store::active_invite_count(&mut *tx, room.0).await? >= ACTIVE_INVITES_PER_ROOM {
            return Err(AppError::Conflict(format!(
                "A room has at most {ACTIVE_INVITES_PER_ROOM} active invite codes. Revoke one first."
            )));
        }
        for _ in 0..3 {
            let code = domain::invite_code(random_bytes()?);
            if let Some(expires_at) =
                store::insert_invite(&mut *tx, &code, room.0, actor.id.0, INVITE_VALID_DAYS).await?
            {
                tx.commit().await?;
                return Ok(Invite {
                    code,
                    room,
                    expires_at,
                });
            }
        }
        Err(AppError::internal("could not find a free invite code"))
    }

    /// The valid invite codes of `room`, for the owner and the room moderators.
    pub async fn invites(&self, actor: &Actor, room: RoomId) -> Result<Vec<Invite>, AppError> {
        self.require_moderator(actor, room).await?;
        Ok(store::active_invites(&self.db, room.0)
            .await?
            .into_iter()
            .map(|(code, expires_at)| Invite {
                code,
                room,
                expires_at,
            })
            .collect())
    }

    /// The owner or a room moderator revokes a code before it expires (FR-11.3). Revoking an
    /// unknown or already revoked code is `Ok`.
    pub async fn revoke_invite(
        &self,
        actor: &Actor,
        room: RoomId,
        code: &str,
    ) -> Result<(), AppError> {
        self.require_moderator(actor, room).await?;
        if let Some(code) = domain::normalize_invite_code(code) {
            store::revoke_invite(&self.db, room.0, &code).await?;
        }
        Ok(())
    }

    /// `actor` joins a private room with an invite code (FR-11.3). A wrong, expired or revoked
    /// code, and a code used by a user removed from the room, all answer "invalid invite code"
    /// (design D3). A member who uses a code again gets the membership. `Conflict` when the
    /// room is full (FR-11.4). `RateLimited` after 10 wrong codes of `actor` or 30 wrong codes
    /// from `ip` in an hour (design D12), an IPv6 address counted by its /64.
    pub async fn join_with_code(
        &self,
        actor: &Actor,
        ip: IpAddr,
        code: &str,
    ) -> Result<Membership, AppError> {
        // Design D12: only wrong codes count, per user and per address. Each attempt is counted
        // before the lookup and given back unless the code was wrong, so attempts at the same
        // time cannot all pass the limit (SR-46). The address is counted by identity's per-IP key,
        // an IPv6 /64 as one address (SR-35).
        let (user, ip) = (actor.id.to_string(), identity::ip_limit_key(ip));
        self.limits.code_failures.check(&user)?;
        if let Err(limited) = self.limits.code_per_ip.check(&ip) {
            self.limits.code_failures.refund(&user);
            return Err(limited);
        }
        let joined = self.join_with_valid_code(actor, code).await;
        if !matches!(joined, Ok(None)) {
            self.limits.code_failures.refund(&user);
            self.limits.code_per_ip.refund(&ip);
        }
        joined?.ok_or_else(invalid_code)
    }

    /// `None` for a code that does not let `actor` in, whatever the reason (design D3).
    async fn join_with_valid_code(
        &self,
        actor: &Actor,
        code: &str,
    ) -> Result<Option<Membership>, AppError> {
        let Some(code) = domain::normalize_invite_code(code) else {
            return Ok(None);
        };
        let Some(room) = store::invite_room(&self.db, &code).await?.map(RoomId) else {
            return Ok(None);
        };

        let mut tx = self.db.begin().await?;
        match store::lock_room(&mut *tx, room.0).await? {
            Some((_, true)) => {}
            _ => return Ok(None),
        }
        if let Some(role) = store::role_of(&mut *tx, room.0, actor.id.0).await? {
            return Ok(Some(Membership {
                room,
                kind: RoomKind::Private,
                role: parse_role(&role)?,
            }));
        }
        if store::is_removed(&mut *tx, room.0, actor.id.0).await? {
            return Ok(None);
        }
        self.add_member(&mut tx, room, actor.id).await?;
        tx.commit().await?;

        self.push(room, "chat.room_changed", &RoomChangedFrame { room });
        self.hub.join_room(actor.id, room);
        Ok(Some(Membership {
            room,
            kind: RoomKind::Private,
            role: RoomRole::Member,
        }))
    }

    async fn require_moderator(&self, actor: &Actor, room: RoomId) -> Result<Membership, AppError> {
        let membership = self.ensure_member(actor.id, room).await?;
        if membership.role.can_moderate() {
            Ok(membership)
        } else {
            Err(AppError::Forbidden)
        }
    }

    /// Locks the open room and returns the role of `user` in it; `NotFound` if either is
    /// missing.
    async fn locked_role(
        &self,
        tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
        room: RoomId,
        user: UserId,
    ) -> Result<RoomRole, AppError> {
        match store::lock_room(&mut **tx, room.0).await? {
            Some((kind, true)) => parse_kind(&kind)?,
            _ => return Err(AppError::NotFound),
        };
        match store::role_of(&mut **tx, room.0, user.0).await? {
            Some(role) => parse_role(&role),
            None => Err(AppError::NotFound),
        }
    }
}

fn invalid_code() -> AppError {
    AppError::Validation("Invalid invite code.".into())
}

/// Random bytes from the operating system (design D4).
fn random_bytes() -> Result<[u8; INVITE_CODE_LEN], AppError> {
    let mut bytes = [0; INVITE_CODE_LEN];
    getrandom::fill(&mut bytes).map_err(|error| AppError::internal(error.to_string()))?;
    Ok(bytes)
}
