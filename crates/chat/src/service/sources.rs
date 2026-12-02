//! How moderation reads and removes chat content (moderation contract K5, FR-15.6).
//! `services/api` registers them with `ModerationService::set_source`.

use async_trait::async_trait;
use kernel::{Actor, AppError, DomainEvent, EventBus, MessageId, Role, RoomId, UserId};
use moderation::{ContentSnapshot, ContentSource};
use realtime::Hub;
use sqlx::PgPool;
use uuid::Uuid;

use super::{ChatService, MessageGoneFrame, RoomClosedFrame, ensure_member, parse_kind, push};
use crate::domain::RoomKind;
use crate::store;

/// What a source needs from chat. Not a `ChatService`: that holds the `ModerationService`,
/// which holds the sources, and the cycle would keep the whole state (and its connection pool)
/// alive after it is dropped.
#[derive(Clone)]
struct Parts {
    db: PgPool,
    events: EventBus,
    hub: Hub,
}

impl Parts {
    fn of(chat: &ChatService) -> Self {
        Self {
            db: chat.db.clone(),
            events: chat.events.clone(),
            hub: chat.hub.clone(),
        }
    }
}

/// Room and private messages (`ContentKind::Message`).
#[derive(Clone)]
pub struct MessageSource(Parts);

impl MessageSource {
    pub fn new(chat: &ChatService) -> Self {
        Self(Parts::of(chat))
    }
}

/// Room names and descriptions (`ContentKind::Room`).
#[derive(Clone)]
pub struct RoomSource(Parts);

impl RoomSource {
    pub fn new(chat: &ChatService) -> Self {
        Self(Parts::of(chat))
    }
}

#[async_trait]
impl ContentSource for MessageSource {
    /// Members of the room, and staff, see a message that is neither deleted nor removed.
    async fn snapshot(&self, viewer: &Actor, id: Uuid) -> Result<ContentSnapshot, AppError> {
        let (room, author, text) = store::message_snapshot(&self.0.db, id)
            .await?
            .ok_or(AppError::NotFound)?;
        if viewer.role < Role::Moderator {
            ensure_member(&self.0.db, viewer.id, RoomId(room)).await?;
        }
        Ok(ContentSnapshot {
            author: UserId(author),
            text,
        })
    }

    /// Hides the message from the members; staff still see it in the history.
    async fn remove(&self, id: Uuid) -> Result<(), AppError> {
        if let Some(room) = store::remove_message(&self.0.db, id).await? {
            let room = RoomId(room);
            push(
                &self.0.hub,
                room,
                "chat.message_removed",
                &MessageGoneFrame {
                    room,
                    id: MessageId(id),
                },
            );
        }
        Ok(())
    }
}

#[async_trait]
impl ContentSource for RoomSource {
    /// Anyone sees an open public room; a private room only its members; staff every room.
    /// The owner is the author.
    async fn snapshot(&self, viewer: &Actor, id: Uuid) -> Result<ContentSnapshot, AppError> {
        let (kind, name, description, owner) = store::room_snapshot(&self.0.db, id)
            .await?
            .ok_or(AppError::NotFound)?;
        let open = store::room_is_open(&self.0.db, id).await?;
        let public = parse_kind(&kind)? == RoomKind::Public && open;
        if viewer.role < Role::Moderator && !public {
            ensure_member(&self.0.db, viewer.id, RoomId(id)).await?;
        }
        let (Some(name), Some(owner)) = (name, owner) else {
            // A direct room has no name and no owner: nothing to report about the room itself.
            return Err(AppError::NotFound);
        };
        let text = match description {
            Some(description) => format!("{name}\n{description}"),
            None => name,
        };
        Ok(ContentSnapshot {
            author: UserId(owner),
            text,
        })
    }

    /// Removes and closes the room: it is shown nowhere and its members lose it (FR-15.6). The
    /// members with the room open get `chat.room_closed`, and `RoomClosed` tells `screenings`.
    async fn remove(&self, id: Uuid) -> Result<(), AppError> {
        if store::remove_room(&self.0.db, id).await? {
            let room = RoomId(id);
            push(
                &self.0.hub,
                room,
                "chat.room_closed",
                &RoomClosedFrame { room },
            );
            self.0.events.publish(DomainEvent::RoomClosed { room });
        }
        Ok(())
    }
}
