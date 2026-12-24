//! How moderation reads and removes chat content (moderation contract K5, FR-15.6).
//! `services/api` registers them with `ModerationService::set_source`.

use async_trait::async_trait;
use identity::AccessPolicy;
use kernel::{Actor, AppError, DomainEvent, EventBus, MessageId, Role, RoomId, UserId};
use moderation::{
    ContentContext, ContentSnapshot, ContentSource, ContextItem, ContextRoom, ContextRoomKind,
};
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
    /// Who may inherit a restored room (SR-42).
    policy: AccessPolicy,
}

impl Parts {
    fn of(chat: &ChatService) -> Self {
        Self {
            db: chat.db.clone(),
            events: chat.events.clone(),
            hub: chat.hub.clone(),
            policy: chat.identity.policy(),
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

/// At most this many items before and after a message (moderation contract, BG-STAFF-05).
const CONTEXT_MAX: u8 = 10;

pub(super) async fn context_room(db: &PgPool, id: Uuid) -> Result<Option<ContextRoom>, AppError> {
    let Some((kind, name)) = store::room_kind_and_name(db, id).await? else {
        return Ok(None);
    };
    let kind = match parse_kind(&kind)? {
        RoomKind::Public => ContextRoomKind::Public,
        RoomKind::Private => ContextRoomKind::Private,
        RoomKind::Direct => ContextRoomKind::Direct,
    };
    Ok(Some(ContextRoom { id, kind, name }))
}

/// Whether `room` is a private conversation (SR-02).
pub(super) async fn room_is_direct(db: &PgPool, room: Uuid) -> Result<bool, AppError> {
    Ok(match store::room_kind_and_name(db, room).await? {
        Some((kind, _)) => parse_kind(&kind)? == RoomKind::Direct,
        None => false,
    })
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
        Ok(ContentSnapshot::by(UserId(author), text))
    }

    /// SR-02: whether the message is in a private conversation, so moderation's domain scan
    /// leaves it alone.
    async fn in_private_conversation(&self, id: Uuid) -> Result<bool, AppError> {
        let Some(room) = store::room_of_message(&self.0.db, id).await? else {
            return Ok(false);
        };
        Ok(room_is_direct(&self.0.db, room).await?)
    }

    /// The message's room, also when it is closed or removed, and the items around the message,
    /// deleted and removed ones included (W-MOD-01, FR-15.6). `around` 0 gives only the room.
    ///
    /// A private conversation never shows more than the message itself: nobody reported the
    /// others, and staff cannot read conversations (SEC-MOD-08).
    async fn context(&self, id: Uuid, around: u8) -> Result<Option<ContentContext>, AppError> {
        let Some(room) = store::room_of_message(&self.0.db, id).await? else {
            return Ok(None);
        };
        let Some(room) = context_room(&self.0.db, room).await? else {
            return Ok(None);
        };
        let rows = match (around, room.kind) {
            (0, _) => Vec::new(),
            (_, ContextRoomKind::Direct) => {
                store::messages_around(&self.0.db, room.id, id, 0).await?
            }
            (_, ContextRoomKind::Public | ContextRoomKind::Private) => {
                let around = i64::from(around.min(CONTEXT_MAX));
                store::messages_around(&self.0.db, room.id, id, around).await?
            }
        };
        Ok(Some(ContentContext {
            room: Some(room),
            around: rows
                .into_iter()
                .map(|row| ContextItem {
                    id: row.id,
                    author: row.author_id.map(UserId),
                    created_at: row.created_at,
                    text: row.text,
                    deleted: row.deleted,
                    removed: row.removed,
                    target: row.id == id,
                })
                .collect(),
            review: None,
            screening: None,
        }))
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

    /// SR-19: the message is shown again; open rooms see it when they reload.
    async fn restore(&self, id: Uuid) -> Result<(), AppError> {
        // A message deleted with its author's account cannot come back (#425 review).
        store::restore_message(&self.0.db, id)
            .await?
            .ok_or(AppError::NotFound)?;
        Ok(())
    }
}

#[async_trait]
impl ContentSource for RoomSource {
    /// Anyone sees an open public room; a private room only its members; staff every room.
    /// The author is who last wrote the name and description, not the owner now: a room passes
    /// on when its owner leaves (SEC-CHAT-15). After that account was deleted, its username.
    async fn snapshot(&self, viewer: &Actor, id: Uuid) -> Result<ContentSnapshot, AppError> {
        let (kind, name, description, writer, writer_name) = store::room_snapshot(&self.0.db, id)
            .await?
            .ok_or(AppError::NotFound)?;
        let open = store::room_is_open(&self.0.db, id).await?;
        let public = parse_kind(&kind)? == RoomKind::Public && open;
        if viewer.role < Role::Moderator && !public {
            ensure_member(&self.0.db, viewer.id, RoomId(id)).await?;
        }
        let Some(name) = name else {
            // A direct room has no name: nothing to report about the room itself.
            return Err(AppError::NotFound);
        };
        let text = match description {
            Some(description) => format!("{name}\n{description}"),
            None => name,
        };
        match (writer, writer_name) {
            (Some(writer), _) => Ok(ContentSnapshot::by(UserId(writer), text)),
            (None, Some(writer_name)) => Ok(ContentSnapshot::of_deleted_account(writer_name, text)),
            // A writer nobody recorded (no owner when the texts' author began to be kept): naming
            // anyone else could pin the texts on the wrong person.
            (None, None) => Err(AppError::NotFound),
        }
    }

    /// The room itself, also when it is closed or removed.
    async fn context(&self, id: Uuid, _around: u8) -> Result<Option<ContentContext>, AppError> {
        Ok(context_room(&self.0.db, id)
            .await?
            .map(|room| ContentContext {
                room: Some(room),
                around: Vec::new(),
                review: None,
                screening: None,
            }))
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

    /// SR-19: the room opens again for its members; what closing it ended (nights, notices)
    /// stays ended.
    async fn restore(&self, id: Uuid) -> Result<(), AppError> {
        // The owner may have deleted their account meanwhile: account deletion passes on only
        // open rooms. The leave rule picks the next owner; with nobody left the room stays
        // closed (#425 review).
        let room = RoomId(id);
        let mut tx = self.0.db.begin().await?;
        let Some((kind, _)) = store::lock_room(&mut *tx, id).await? else {
            return Err(AppError::NotFound);
        };
        let mut new_owner = None;
        let reopen = if store::has_owner(&mut *tx, id).await? {
            true
        } else {
            let kind = parse_kind(&kind)?;
            new_owner =
                super::rooms::pass_ownership_locked(&mut tx, &self.0.policy, room, kind).await?;
            new_owner.is_some()
        };
        store::restore_room(&mut tx, id, reopen).await?;
        tx.commit().await?;
        if let Some(owner) = new_owner {
            self.0
                .events
                .publish(DomainEvent::RoomOwnerChanged { room, owner });
        }
        Ok(())
    }
}
