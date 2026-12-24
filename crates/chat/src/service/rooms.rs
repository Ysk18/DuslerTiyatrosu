//! Rooms: create, edit, list, join and leave (FR-11.1, FR-11.2, FR-11.6, FR-11.7, FR-11.14).

use std::collections::{HashMap, HashSet};

use identity::{AccessPolicy, VerificationService};
use kernel::{Actor, AppError, DomainEvent, EventBus, RoomId, UserId};
use moderation::{ContentKind, ContentRef};
use realtime::{ConnectionId, Hub};
use sqlx::{PgConnection, PgExecutor};
use uuid::Uuid;

use super::{
    ChatService, MemberLeftFrame, RoomChangedFrame, commit_leave, parse_kind, parse_role, push,
    timeline_item,
};
use crate::domain::{
    self, Membership, MyRoom, NewRoom, PUBLIC_ROOMS_PAGE, PublicRoom, ROOM_MEMBER_LIMIT,
    ROOMS_PER_USER, RoomDetails, RoomKind, RoomRole, SEARCH_MAX,
};
use crate::store;

impl ChatService {
    /// Creates a room owned by `actor` (FR-11.1) and returns its id. The name and the
    /// description pass the content filter (FR-15.1).
    ///
    /// Public rooms are only for verified users (FR-03.6): `VerificationService::is_verified`
    /// decides, anyone else gets `Forbidden`. At most 10 rooms a day per user (design D12).
    pub async fn create_room(&self, actor: &Actor, new: NewRoom) -> Result<RoomId, AppError> {
        self.limits.create_room.check(&actor.id.to_string())?;
        match new.kind {
            RoomKind::Private => {}
            RoomKind::Public => {
                let verified = self.verification.is_verified(&[actor.id]).await?;
                if !verified.contains(&actor.id) {
                    return Err(AppError::Forbidden);
                }
            }
            RoomKind::Direct => {
                return Err(AppError::Validation(
                    "A private conversation is opened with a match, not created.".into(),
                ));
            }
        }
        let name = domain::room_name(&new.name)?;
        let description = domain::room_description(new.description.as_deref())?;
        let id = Uuid::now_v7();
        self.screen_room(actor, id, &name, description.as_deref())
            .await?;
        let writer = self.username(actor.id).await?;

        let mut tx = self.db.begin().await?;
        ensure_room_slot(&mut tx, actor.id).await?;
        store::insert_room(
            &mut *tx,
            id,
            new.kind.as_str(),
            Some(&name),
            description.as_deref(),
            Some(store::TextBy {
                user: actor.id.0,
                name: writer.as_deref(),
            }),
        )
        .await?;
        store::insert_member(&mut *tx, id, actor.id.0, RoomRole::Owner.as_str()).await?;
        tx.commit().await?;

        let room = RoomId(id);
        self.hub.join_room(actor.id, room);
        Ok(room)
    }

    /// Changes the name and the description (FR-11.6). Only the owner may, at most 20 times an
    /// hour (#466: a change tells every member with the room open). `actor` becomes the writer
    /// that a report of the room names (SEC-CHAT-15).
    pub async fn edit_room(
        &self,
        actor: &Actor,
        room: RoomId,
        name: &str,
        description: Option<&str>,
    ) -> Result<(), AppError> {
        self.limits.edit_room.check(&actor.id.to_string())?;
        let membership = self.ensure_member(actor.id, room).await?;
        if membership.role != RoomRole::Owner {
            return Err(AppError::Forbidden);
        }
        let name = domain::room_name(name)?;
        let description = domain::room_description(description)?;
        self.screen_room(actor, room.0, &name, description.as_deref())
            .await?;
        let writer = self.username(actor.id).await?;
        let texts = store::TextBy {
            user: actor.id.0,
            name: writer.as_deref(),
        };
        // The same name and description again tell the room nothing.
        if store::update_room(&self.db, room.0, &name, description.as_deref(), texts).await? {
            self.push(room, "chat.room_changed", &RoomChangedFrame { room });
        }
        Ok(())
    }

    /// The room as `actor`, a member, sees it. `NotFound` for anyone else, and for a private
    /// conversation while a block exists between its two members (FR-11.12, SEC-CHAT-13).
    pub async fn room(&self, actor: &Actor, room: RoomId) -> Result<RoomDetails, AppError> {
        let (kind, name, description, role, muted, members) =
            store::room_details(&self.db, room.0, actor.id.0)
                .await?
                .ok_or(AppError::NotFound)?;
        let (kind, role) = (parse_kind(&kind)?, parse_role(&role)?);
        let other = match kind {
            RoomKind::Direct => self.other_in_conversation(actor.id, room).await?,
            RoomKind::Public | RoomKind::Private => None,
        };
        let successor = match role {
            RoomRole::Owner => self.next_owner(actor, room, kind).await?,
            RoomRole::Moderator | RoomRole::Member => None,
        };
        let people = self
            .people(Some(actor), successor.into_iter().chain(other))
            .await?;
        Ok(RoomDetails {
            id: room,
            kind,
            name,
            description,
            members,
            role,
            successor: successor.and_then(|user| people.get(user)),
            other: other.and_then(|user| people.get(user)),
            muted,
        })
    }

    /// Who becomes the owner of `room` if `owner` leaves now (BG-CHAT-05): the rule of
    /// [`leave_locked`], read without the room lock, so someone may join or leave before the
    /// owner does; the leave itself decides.
    async fn next_owner(
        &self,
        owner: &Actor,
        room: RoomId,
        kind: RoomKind,
    ) -> Result<Option<UserId>, AppError> {
        let mut conn = self.db.acquire().await?;
        let mut others = members_with_roles(&mut *conn, room).await?;
        others.retain(|(user, _)| *user != owner.id.0);
        let heir = heir(&mut conn, &self.identity.policy(), kind, &others).await?;
        Ok(heir.map(|heir| UserId(heir.user)))
    }

    /// An open public room as Discover shows it, for any logged-in user, member or not
    /// (BG-CHAT-09). `NotFound` for a private room, a private conversation, a closed or removed
    /// room and an unknown id alike.
    pub async fn public_room(&self, room: RoomId) -> Result<PublicRoom, AppError> {
        store::public_room(&self.db, room.0)
            .await?
            .map(public_room)
            .ok_or(AppError::NotFound)
    }

    /// `actor` mutes (`true`) or unmutes the counters of `room` (BG-CHAT-12): a per-member switch
    /// with no end time, gone when they leave. The room's `unread` is still counted: the clients
    /// leave a muted room out of their totals. A muted private conversation publishes no
    /// `DirectMessageSent` for `actor`, so it causes no notice ([`ChatService::send`]). Twice is
    /// fine. `NotFound` for a non-member.
    pub async fn set_muted(
        &self,
        actor: &Actor,
        room: RoomId,
        muted: bool,
    ) -> Result<(), AppError> {
        self.ensure_member(actor.id, room).await?;
        match store::set_muted(&self.db, room.0, actor.id.0, muted).await? {
            // They left or were removed since the check above.
            0 => Err(AppError::NotFound),
            _ => Ok(()),
        }
    }

    /// One page of the public rooms, most members first, optionally only those whose name
    /// contains `search` (FR-11.2). Pages start at 0 and hold 20 rooms. Private and direct
    /// rooms never appear.
    pub async fn public_rooms(
        &self,
        search: Option<&str>,
        page: u32,
    ) -> Result<Vec<PublicRoom>, AppError> {
        let search = search.map(str::trim).filter(|s| !s.is_empty());
        if search.is_some_and(|search| search.chars().count() > SEARCH_MAX) {
            return Err(AppError::Validation(format!(
                "A search has at most {SEARCH_MAX} characters."
            )));
        }
        let pattern = search.map(domain::like_pattern);
        let rows = store::public_rooms(
            &self.db,
            pattern.as_deref(),
            PUBLIC_ROOMS_PAGE,
            i64::from(page) * PUBLIC_ROOMS_PAGE,
        )
        .await?;
        Ok(rows.into_iter().map(public_room).collect())
    }

    /// `actor` joins a public room (FR-11.2). Joining a room one is already in returns the
    /// membership. `NotFound` for a private, direct, closed or unknown room; `Forbidden` for a
    /// removed user (FR-11.5); `Conflict` when the room is full (FR-11.4).
    pub async fn join_public_room(
        &self,
        actor: &Actor,
        room: RoomId,
    ) -> Result<Membership, AppError> {
        self.limits.join_public.check(&actor.id.to_string())?;
        let mut tx = self.db.begin().await?;
        let (kind, open) = store::lock_room(&mut *tx, room.0)
            .await?
            .ok_or(AppError::NotFound)?;
        if !open {
            return Err(AppError::NotFound);
        }
        let kind = parse_kind(&kind)?;
        if let Some(role) = store::role_of(&mut *tx, room.0, actor.id.0).await? {
            if kind == RoomKind::Direct {
                // Hidden by a block like on every other call (SEC-CHAT-08); identity is asked
                // after the room lock is let go.
                drop(tx);
                return self.ensure_member(actor.id, room).await;
            }
            return Ok(Membership {
                room,
                kind,
                role: parse_role(&role)?,
            });
        }
        if kind != RoomKind::Public {
            return Err(AppError::NotFound);
        }
        if store::is_removed(&mut *tx, room.0, actor.id.0).await? {
            return Err(AppError::Forbidden);
        }
        self.add_member(&mut tx, room, actor.id).await?;
        tx.commit().await?;

        self.push(room, "chat.room_changed", &RoomChangedFrame { room });
        self.hub.join_room(actor.id, room);
        Ok(Membership {
            room,
            kind,
            role: RoomRole::Member,
        })
    }

    /// `actor` leaves `room` (FR-11.5). When the owner leaves, the longest-standing room
    /// moderator, otherwise the longest-standing member, becomes the owner, of a public room only
    /// a verified one (with none it becomes private, design D18); when the last member leaves,
    /// the room is closed (FR-11.7). A private conversation cannot be left.
    pub async fn leave_room(&self, actor: &Actor, room: RoomId) -> Result<(), AppError> {
        let mut tx = self.db.begin().await?;
        let (kind, open) = store::lock_room(&mut *tx, room.0)
            .await?
            .ok_or(AppError::NotFound)?;
        let role = match store::role_of(&mut *tx, room.0, actor.id.0).await? {
            Some(role) if open => parse_role(&role)?,
            _ => return Err(AppError::NotFound),
        };
        let kind = parse_kind(&kind)?;
        if kind == RoomKind::Direct {
            // A conversation hidden by a block is `NotFound` like on every other call
            // (SEC-CHAT-08); identity is asked after the room lock is let go.
            drop(tx);
            self.ensure_member(actor.id, room).await?;
            return Err(AppError::Validation(
                "A private conversation cannot be left.".into(),
            ));
        }
        let policy = self.identity.policy();
        let left = leave_locked(&mut tx, &policy, room, kind, actor.id, role).await?;
        let (hub, events, user) = (self.hub.clone(), self.events.clone(), actor.id);
        commit_leave(tx, self.hub.clone(), user, room, move || {
            announce_left(&hub, &events, room, user, left);
        })
        .await
    }

    /// The open rooms and private conversations of `actor`, the most recently active first,
    /// with their unread counters (FR-11.14, FR-11.16) and the newest item `actor` sees
    /// (BG-CHAT-10). A conversation with a user blocked with
    /// `actor` is left out (FR-11.12), and hidden authors' messages are not unread
    /// ([`ChatService::hidden_authors`]), except a blocked member's in a room `actor` runs
    /// (SR-16).
    pub async fn my_rooms(&self, actor: &Actor) -> Result<Vec<MyRoom>, AppError> {
        let blocked: Vec<Uuid> = self
            .identity
            .policy()
            .blocked_with(actor.id)
            .await?
            .into_iter()
            .map(|user| user.0)
            .collect();
        let hidden = self.hidden_authors(actor).await?;
        let staff_hidden: Vec<Uuid> = hidden
            .iter()
            .filter(|user| !blocked.contains(user))
            .copied()
            .collect();
        // The room collapses the messages of the authors `actor` blocked, so its preview skips
        // them; a member who blocked `actor` stays in it (`store::my_rooms`).
        let mut staff_unpreviewed = staff_hidden.clone();
        staff_unpreviewed.extend(
            self.identity
                .policy()
                .blocks_of(actor.id)
                .await?
                .into_iter()
                .map(|user| user.0),
        );
        let rows = store::my_rooms(
            &self.db,
            actor.id.0,
            &hidden,
            &blocked,
            &staff_hidden,
            &staff_unpreviewed,
        )
        .await?;
        let newest: Vec<Uuid> = rows.iter().filter_map(|row| row.last_item).collect();
        let mut last = store::items(&self.db, &newest)
            .await?
            .into_iter()
            // Removed by moderation since the rooms were read.
            .filter(|item| !item.removed)
            .map(|item| Ok((item.id, timeline_item(item)?)))
            .collect::<Result<HashMap<_, _>, AppError>>()?;
        rows.into_iter()
            .map(|row| {
                Ok(MyRoom {
                    id: RoomId(row.id),
                    kind: parse_kind(&row.kind)?,
                    name: row.name,
                    other: row.other.map(UserId),
                    role: parse_role(&row.role)?,
                    members: row.members,
                    unread: row.unread,
                    muted: row.muted,
                    last: row.last_item.and_then(|item| last.remove(&item)),
                })
            })
            .collect()
    }

    /// Subscribes a new `/ws` connection of `actor` to their open rooms and conversations, so
    /// it receives their live frames (FR-11.5). `services/api` calls it right after
    /// `Hub::connect`; rooms joined later reach the connection through `Hub::join_room`.
    ///
    /// The rooms are read twice. A leave that commits between the first read and the
    /// subscription has already called `Hub::leave_room`, before this connection had the room;
    /// the second read finds it gone and unsubscribes it, so a former member never keeps
    /// receiving the room.
    pub async fn subscribe_rooms(
        &self,
        actor: &Actor,
        connection: ConnectionId,
    ) -> Result<(), AppError> {
        let rooms: Vec<Uuid> = store::open_room_ids(&self.db, actor.id.0)
            .await?
            .into_iter()
            .map(|(room, _)| room)
            .collect();
        for room in &rooms {
            self.hub.subscribe(connection, RoomId(*room));
        }
        let still: HashSet<Uuid> = store::open_room_ids(&self.db, actor.id.0)
            .await?
            .into_iter()
            .map(|(room, _)| room)
            .collect();
        for room in rooms.into_iter().filter(|room| !still.contains(room)) {
            self.hub.leave_room(actor.id, RoomId(room));
        }
        Ok(())
    }

    /// `actor` opened `room`: its unread counter goes back to 0 (FR-11.14), and a private
    /// conversation's message notice is read too (BG-CHAT-14). Group rooms cause no message
    /// notices. The read mark is what counts: if the notice cannot be marked, that is only logged
    /// and the next read repairs the bell.
    pub async fn mark_read(&self, actor: &Actor, room: RoomId) -> Result<(), AppError> {
        let membership = self.ensure_member(actor.id, room).await?;
        store::mark_read(&self.db, room.0, actor.id.0).await?;
        if membership.kind == RoomKind::Direct
            && let Some(notifications) = &self.notifications
            && let Err(error) = notifications.mark_conversation_read(actor, room).await
        {
            tracing::warn!(%error, "could not mark the message notice of a conversation read");
        }
        Ok(())
    }

    /// Adds `user` as a member inside a transaction that holds the room lock, unless the room is
    /// full (FR-11.4).
    pub(super) async fn add_member(
        &self,
        tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
        room: RoomId,
        user: UserId,
    ) -> Result<(), AppError> {
        if store::member_count(&mut **tx, room.0).await? >= ROOM_MEMBER_LIMIT {
            return Err(AppError::Conflict("room is full".into()));
        }
        ensure_room_slot(tx, user).await?;
        store::insert_member(&mut **tx, room.0, user.0, RoomRole::Member.as_str()).await?;
        Ok(())
    }

    /// `user`'s username now, kept with the room's texts for after the account is deleted
    /// (SEC-CHAT-15, ADR 0020).
    async fn username(&self, user: UserId) -> Result<Option<String>, AppError> {
        Ok(self.identity.usernames(&[user]).await?.remove(&user))
    }

    /// The content filter over a room's name and description (FR-11.1, FR-15.1).
    async fn screen_room(
        &self,
        actor: &Actor,
        room: Uuid,
        name: &str,
        description: Option<&str>,
    ) -> Result<(), AppError> {
        let text = match description {
            Some(description) => format!("{name}\n{description}"),
            None => name.to_owned(),
        };
        let target = ContentRef {
            kind: ContentKind::Room,
            id: room,
        };
        self.moderation.screen(actor.id, target, &text).await
    }
}

fn public_room((id, name, description, owner, members): store::PublicRoomRow) -> PublicRoom {
    PublicRoom {
        id: RoomId(id),
        name,
        description,
        owner: UserId(owner),
        members,
    }
}

/// Refuses a new room for `user` who is already in `ROOMS_PER_USER` open rooms (design D13).
/// Holds `user`'s joins until the transaction ends, so two joins at once cannot both pass.
async fn ensure_room_slot(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    user: UserId,
) -> Result<(), AppError> {
    store::lock_rooms_of(&mut **tx, user.0).await?;
    if store::open_room_count(&mut **tx, user.0).await? >= ROOMS_PER_USER {
        return Err(AppError::Conflict(format!(
            "You are in {ROOMS_PER_USER} rooms. Leave one first."
        )));
    }
    Ok(())
}

/// The members of `room` with their roles, longest-standing first: what `domain::next_owner` takes.
async fn members_with_roles(
    db: impl PgExecutor<'_>,
    room: RoomId,
) -> Result<Vec<(Uuid, RoomRole)>, AppError> {
    store::members_with_roles(db, room.0)
        .await?
        .into_iter()
        .map(|(user, role)| Ok((user, parse_role(&role)?)))
        .collect()
}

/// The heir among `members` (longest-standing first) of a room of `kind`, by
/// [`domain::next_owner`] (SR-41, SR-42): suspensions, and the blue tick for a public room, are
/// read on `conn`, the connection that holds the room lock. Asking identity through the pool
/// here would take a second connection while the lock is held (#442 review, `tests/pool.rs`).
async fn heir(
    conn: &mut PgConnection,
    policy: &AccessPolicy,
    kind: RoomKind,
    members: &[(Uuid, RoomRole)],
) -> Result<Option<domain::Heir>, AppError> {
    if members.is_empty() {
        return Ok(None);
    }
    let ids: Vec<UserId> = members.iter().map(|(user, _)| UserId(*user)).collect();
    let suspended: HashSet<Uuid> = policy
        .suspended_among_on(&mut *conn, &ids)
        .await?
        .into_iter()
        .map(|user| user.0)
        .collect();
    let public = kind == RoomKind::Public;
    let verified: HashSet<Uuid> = if public {
        let ticks = VerificationService::is_verified_on(conn, &ids).await?;
        ticks.into_iter().map(|user| user.0).collect()
    } else {
        HashSet::new()
    };
    Ok(domain::next_owner(members, public, &verified, &suspended))
}

/// What a leave did to the room besides removing the member.
#[derive(Debug, Clone, Copy)]
pub(super) struct Left {
    /// The last member left, so the room is closed.
    closed: bool,
    /// Who became the owner because the owner left.
    new_owner: Option<UserId>,
}

/// `user` leaves the group room `room` of `kind`, whose row the caller holds locked
/// (`store::lock_room`) and in which `user` has `role`. When the owner leaves, the heir of
/// [`domain::next_owner`] becomes the owner (a public room without a verified member becomes
/// private first); when nobody is left who may take it (only suspended members stay), the room
/// is closed (FR-11.7; SR-41, SR-42). Shared by
/// `leave_room` and account deletion (`AccountDeletion`), so the rule exists once. Publishes
/// nothing: call [`announce_left`] after the commit.
pub(super) async fn leave_locked(
    conn: &mut PgConnection,
    policy: &AccessPolicy,
    room: RoomId,
    kind: RoomKind,
    user: UserId,
    role: RoomRole,
) -> Result<Left, AppError> {
    store::delete_member(&mut *conn, room.0, user.0).await?;
    if role != RoomRole::Owner {
        return Ok(Left {
            closed: false,
            new_owner: None,
        });
    }
    let new_owner = pass_ownership_locked(&mut *conn, policy, room, kind).await?;
    if new_owner.is_none() {
        store::close_room(&mut *conn, room.0).await?;
    }
    Ok(Left {
        closed: new_owner.is_none(),
        new_owner,
    })
}

/// Makes the next owner of `room` (`kind`, locked by the caller) by the succession rule
/// (`domain::next_owner`, design D18): the longest-standing room moderator, otherwise the
/// longest-standing member; a public room only to a verified one, and with none it becomes
/// private; never to a suspended member. `None` when nobody is left who may take it. The one
/// place of the succession rule: a leave and an Admin's restore of a removed room whose owner is
/// gone both use it (#425 review).
pub(super) async fn pass_ownership_locked(
    conn: &mut PgConnection,
    policy: &AccessPolicy,
    room: RoomId,
    kind: RoomKind,
) -> Result<Option<UserId>, AppError> {
    let remaining = members_with_roles(&mut *conn, room).await?;
    let Some(heir) = heir(&mut *conn, policy, kind, &remaining).await? else {
        return Ok(None);
    };
    if heir.becomes_private {
        store::make_private(&mut *conn, room.0).await?;
    }
    store::set_role(&mut *conn, room.0, heir.user, RoomRole::Owner.as_str()).await?;
    Ok(Some(UserId(heir.user)))
}

/// What the room learns after [`leave_locked`] committed: the members get `chat.member_left` with
/// the new owner, if any, then the user's sockets leave the room, screenings gets
/// `RoomMemberLeft` and, when the room closed, `RoomClosed`. `RoomOwnerChanged` is for the new
/// owner's notice (BG-CHAT-13). The frame goes first, so the user's other devices hear it too
/// (design D17).
pub(super) fn announce_left(hub: &Hub, events: &EventBus, room: RoomId, user: UserId, left: Left) {
    push(
        hub,
        room,
        "chat.member_left",
        &MemberLeftFrame {
            room,
            user,
            owner: left.new_owner,
        },
    );
    hub.leave_room(user, room);
    events.publish(DomainEvent::RoomMemberLeft { room, user });
    if let Some(owner) = left.new_owner {
        events.publish(DomainEvent::RoomOwnerChanged { room, owner });
    }
    if left.closed {
        events.publish(DomainEvent::RoomClosed { room });
    }
}
