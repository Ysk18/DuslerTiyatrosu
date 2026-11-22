//! How moderation reads and removes chat content (moderation contract K5, FR-15.6).
//! `services/api` registers them with `ModerationService::set_source`.

use async_trait::async_trait;
use kernel::{Actor, AppError, DomainEvent, Role, RoomId, UserId};
use moderation::{ContentSnapshot, ContentSource};
use serde_json::json;
use uuid::Uuid;

use super::{ChatService, parse_kind};
use crate::domain::RoomKind;
use crate::store;

/// Room and private messages (`ContentKind::Message`).
#[derive(Clone)]
pub struct MessageSource(pub ChatService);

/// Room names and descriptions (`ContentKind::Room`).
#[derive(Clone)]
pub struct RoomSource(pub ChatService);

#[async_trait]
impl ContentSource for MessageSource {
    /// Members of the room, and staff, see a message that is neither deleted nor removed.
    async fn snapshot(&self, viewer: &Actor, id: Uuid) -> Result<ContentSnapshot, AppError> {
        let (room, author, text) = store::message_snapshot(&self.0.db, id)
            .await?
            .ok_or(AppError::NotFound)?;
        if viewer.role < Role::Moderator {
            self.0.ensure_member(viewer.id, RoomId(room)).await?;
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
            self.0.push(
                room,
                "chat.message_removed",
                &json!({ "room": room, "id": id }),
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
            self.0.ensure_member(viewer.id, RoomId(id)).await?;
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
            self.0
                .push(room, "chat.room_closed", &json!({ "room": room }));
            self.0.events.publish(DomainEvent::RoomClosed { room });
        }
        Ok(())
    }
}
