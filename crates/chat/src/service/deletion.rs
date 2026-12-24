//! Chat's part of account deletion (FR-01.19, FR-11.7; ADR 0023). `services/api` registers it
//! with `IdentityService::with_deletion_step`.

use async_trait::async_trait;
use identity::{AccessPolicy, AccountDeletionStep, AfterCommit};
use kernel::{AppError, DomainEvent, EventBus, RoomId, UserId};
use realtime::Hub;
use sqlx::PgConnection;

use super::rooms::{announce_left, leave_locked};
use super::{ChatService, RoomClosedFrame, parse_kind, parse_role, push};
use crate::domain::RoomKind;
use crate::store;

/// Runs inside the deletion's transaction, before the `identity.users` row goes:
///
/// - a room the user is a member of: they leave it as with `leave_room`, so a room they owned
///   passes to the next owner, and a room they were the last member of is closed;
/// - a private conversation: it is closed, so it disappears for the other side (gone from
///   their list; every call on it answers `NotFound`).
///
/// The cascade then removes the user's own rows. Frames and events go out after the commit.
/// Holds the bus, the hub and identity's access policy, never a `ChatService` (no reference
/// cycle through identity). The heir of a room is read on the deletion's own connection
/// (`tests/pool.rs`).
#[derive(Clone)]
pub struct AccountDeletion {
    events: EventBus,
    hub: Hub,
    policy: AccessPolicy,
}

impl AccountDeletion {
    pub fn new(chat: &ChatService) -> Self {
        Self {
            events: chat.events.clone(),
            hub: chat.hub.clone(),
            policy: chat.identity.policy(),
        }
    }
}

#[async_trait]
impl AccountDeletionStep for AccountDeletion {
    fn name(&self) -> &'static str {
        "chat"
    }

    /// Identity logs only this step's name when it fails, so the cause (a deadlock, a schema
    /// problem) is logged here, without the user id.
    async fn before_delete(
        &self,
        conn: &mut PgConnection,
        user: UserId,
    ) -> Result<AfterCommit, AppError> {
        self.leave_everything(conn, user)
            .await
            .inspect_err(|error| tracing::warn!(%error, "chat account deletion step failed"))
    }
}

impl AccountDeletion {
    async fn leave_everything(
        &self,
        conn: &mut PgConnection,
        user: UserId,
    ) -> Result<AfterCommit, AppError> {
        let mut left = Vec::new();
        let mut conversations = Vec::new();
        // Room id order: the same lock order for every deletion (store::open_rooms_of).
        for room in store::open_rooms_of(&mut *conn, user.0).await? {
            let room = RoomId(room);
            let Some((kind, open)) = store::lock_room(&mut *conn, room.0).await? else {
                continue;
            };
            let Some(role) = store::role_of(&mut *conn, room.0, user.0).await? else {
                continue;
            };
            if !open {
                continue;
            }
            let kind = parse_kind(&kind)?;
            if kind == RoomKind::Direct {
                store::close_room(&mut *conn, room.0).await?;
                conversations.push(room);
            } else {
                let role = parse_role(&role)?;
                let outcome = leave_locked(conn, &self.policy, room, kind, user, role).await?;
                left.push((room, outcome));
            }
        }

        let (events, hub) = (self.events.clone(), self.hub.clone());
        Ok(AfterCommit::new(async move {
            for (room, outcome) in left {
                announce_left(&hub, &events, room, user, outcome);
            }
            for room in conversations {
                hub.leave_room(user, room);
                push(&hub, room, "chat.room_closed", &RoomClosedFrame { room });
                events.publish(DomainEvent::RoomClosed { room });
            }
        }))
    }
}
