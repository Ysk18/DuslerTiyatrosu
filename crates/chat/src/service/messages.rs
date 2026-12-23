//! Messages: send, history and delete (FR-11.8–FR-11.11).

use kernel::{Actor, AppError, DomainEvent, MessageId, Role, RoomId, UserId};
use moderation::{ContentKind, ContentRef};
use uuid::Uuid;

use super::{ChatService, MessageGoneFrame, timeline_item};
use crate::domain::{
    self, HISTORY_PAGE, ItemContent, Membership, NewMessage, RoomKind, TimelineItem,
};
use crate::store;

/// The foreign key of `chat.messages.reply_to`.
const REPLY_KEY: &str = "messages_reply_to_fkey";

fn cannot_reply() -> AppError {
    AppError::Validation("You can't reply to this message.".into())
}

impl ChatService {
    /// A member sends a text message to `room` (FR-11.8), optionally tagged as a spoiler with
    /// the film it is about (FR-11.11) or as an answer to another message (BG-CHAT-11). The text passes the content filter first (FR-15.1,
    /// FR-15.3); a blocked text is refused and nothing is stored. The message is stored, then
    /// `MessageSent` is published and the frame goes to the room (design D6). In a private
    /// conversation `DirectMessageSent` follows, naming the other user for the notification, unless
    /// they muted it (BG-CHAT-12). At most 30 messages a minute per user (design D12).
    pub async fn send(
        &self,
        actor: &Actor,
        room: RoomId,
        message: NewMessage,
    ) -> Result<TimelineItem, AppError> {
        self.limits.send.check(&actor.id.to_string())?;
        let membership = self.ensure_member(actor.id, room).await?;
        let text = domain::message_text(&message.text)?;
        if let Some(quoted) = message.reply_to {
            self.ensure_can_reply(actor, &membership, quoted).await?;
        }
        let id = Uuid::now_v7();
        let target = ContentRef {
            kind: ContentKind::Message,
            id,
        };
        // SR-02: a private conversation's text is refused by a block like any other, but a
        // flag copies nothing into the staff queue; staff see it only when a member reports it.
        if membership.kind == RoomKind::Direct {
            self.moderation
                .screen_private(actor.id, target, text)
                .await?;
        } else {
            self.moderation.screen(actor.id, target, text).await?;
        }

        let spoiler = message
            .spoiler
            .map(|spoiler| (true, spoiler.film.map(|film| film.0)));
        let quoted = message.reply_to.map(|quoted| quoted.0);
        store::insert_message(&self.db, id, room.0, actor.id.0, text, spoiler, quoted)
            .await
            .map_err(|error| match &error {
                // The quoted message went with its author's account since the check above.
                sqlx::Error::Database(db) if db.constraint() == Some(REPLY_KEY) => cannot_reply(),
                sqlx::Error::Database(db) if db.is_foreign_key_violation() => {
                    AppError::Validation("Unknown film.".into())
                }
                _ => AppError::from(error),
            })?;

        let item = self.item(id).await?;
        self.events.publish(DomainEvent::MessageSent {
            room,
            message: MessageId(id),
            author: actor.id,
        });
        if membership.kind == RoomKind::Direct {
            let other = store::other_member(&self.db, room.0, actor.id.0).await?;
            if let Some((recipient, false)) = other {
                self.events.publish(DomainEvent::DirectMessageSent {
                    room,
                    message: MessageId(id),
                    author: actor.id,
                    recipient: UserId(recipient),
                });
            }
        }
        // The message is stored and announced already: a frame that cannot be built is only
        // logged, and the sender still gets an answer, so a retry does not send it twice.
        self.push_item(item.clone()).await;
        Ok(item)
    }

    /// Whether `actor` may quote `quoted` in `room` (BG-CHAT-11): a text message of this room that
    /// they see, neither deleted nor removed. Every refusal is the same answer, so it does not
    /// tell whether a message exists that `actor` cannot see (SEC-CHAT-11).
    async fn ensure_can_reply(
        &self,
        actor: &Actor,
        membership: &Membership,
        quoted: MessageId,
    ) -> Result<(), AppError> {
        let room = membership.room;
        let row = store::item(&self.db, quoted.0)
            .await?
            .filter(|row| row.room_id == room.0 && !row.removed)
            .ok_or_else(cannot_reply)?;
        let item = timeline_item(row)?;
        let (ItemContent::Text { .. }, Some(author)) = (item.content, item.author) else {
            return Err(cannot_reply());
        };
        // The room staff answer the messages they see (SR-16).
        if self
            .visibility(actor, membership)
            .await?
            .hidden
            .contains(&author.0)
        {
            return Err(cannot_reply());
        }
        Ok(())
    }

    /// One page of the room's timeline for a member: the 50 newest items before `before`
    /// (the id of the oldest item already shown), newest first (FR-11.9). Removed messages are
    /// missing, except for Moderators and Admins (FR-15.6), and so are the messages of users
    /// blocked with `actor` and of suspended users ([`ChatService::hidden_authors`]). The owner
    /// and the room moderators still get a blocked member's messages, with `from_blocked`, so a
    /// block never hides a room's messages from the people who run it (SR-16).
    pub async fn history(
        &self,
        actor: &Actor,
        room: RoomId,
        before: Option<MessageId>,
    ) -> Result<Vec<TimelineItem>, AppError> {
        let membership = self.ensure_member(actor.id, room).await?;
        let staff = actor.role >= Role::Moderator;
        let seen = self.visibility(actor, &membership).await?;
        let before = before.map(|id| id.0);
        store::history(&self.db, room.0, before, staff, &seen.hidden, HISTORY_PAGE)
            .await?
            .into_iter()
            .map(|row| {
                let mut item = timeline_item(row)?;
                item.from_blocked = seen.collapses(&item);
                Ok(item)
            })
            .collect()
    }

    /// The author deletes their own message, or the owner or a room moderator deletes any
    /// message in their room (FR-11.10). The others then see "message deleted". Deleting a
    /// deleted message is `Ok`; cards go with their Movie Night or Film Event.
    pub async fn delete_message(
        &self,
        actor: &Actor,
        room: RoomId,
        message: MessageId,
    ) -> Result<(), AppError> {
        let membership = self.ensure_member(actor.id, room).await?;
        let item = match store::item(&self.db, message.0).await? {
            Some(row) if row.room_id == room.0 && !row.removed => timeline_item(row)?,
            _ => return Err(AppError::NotFound),
        };
        match item.content {
            ItemContent::Deleted => return Ok(()),
            ItemContent::Card { .. } => {
                return Err(AppError::Validation(
                    "A card goes when its Movie Night or Film Event is cancelled.".into(),
                ));
            }
            ItemContent::Text { .. } => {}
        }
        if item.author != Some(actor.id) && !membership.role.can_moderate() {
            return Err(AppError::Forbidden);
        }
        store::delete_message(&self.db, message.0, actor.id.0).await?;
        self.push(
            room,
            "chat.message_deleted",
            &MessageGoneFrame { room, id: message },
        );
        Ok(())
    }
}
