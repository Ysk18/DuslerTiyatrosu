//! Spoiler marks (FR-11.17) and their count for the moderator queue (FR-15.12, moderation
//! contract K6).

use kernel::{Actor, AppError, DomainEvent, MessageId, RoomId, UserId};
use moderation::SpoilerMark;
use time::OffsetDateTime;

use super::{ChatService, SpoilerMarkFrame, timeline_item};
use crate::domain::{
    self, ItemContent, MarkTime, Membership, RoomKind, SPOILER_MARKS_HANDED_MAX, TimelineItem,
};
use crate::store;

impl ChatService {
    /// The owner or a room moderator marks someone else's message as a spoiler instead of
    /// deleting it (FR-11.17). Every reader then sees it hidden, without a film title. After the
    /// commit the author's devices and the other members get `chat.spoiler_mark`,
    /// `SpoilerMarked` tells the author (FR-12.1), and the author's counted marks go to
    /// moderation (FR-15.12).
    ///
    /// - `Forbidden`: a member who is not the owner or a room moderator, or a private
    ///   conversation (it has no room moderators).
    /// - `NotFound`: no such message in this room.
    /// - `Validation`: one's own message, a card, a deleted message, or a message its author
    ///   already tagged as a spoiler.
    /// - Marking a marked message again is `Ok` and changes nothing.
    /// - `RateLimited`: 30 marks set or removed by `actor` in an hour, both together (SR-17).
    pub async fn mark_spoiler(
        &self,
        actor: &Actor,
        room: RoomId,
        message: MessageId,
    ) -> Result<(), AppError> {
        self.limits.spoiler_marks.check(&actor.id.to_string())?;
        let membership = self.ensure_member(actor.id, room).await?;
        ensure_room_moderator(&membership)?;
        let item = self.message_in(room, message).await?;
        let author = match item.content {
            ItemContent::Card { .. } => {
                return Err(AppError::Validation(
                    "Only text messages can be marked as spoilers.".into(),
                ));
            }
            ItemContent::Deleted => {
                return Err(AppError::Validation("This message was deleted.".into()));
            }
            ItemContent::Text { marked: true, .. } => return Ok(()),
            ItemContent::Text {
                spoiler: Some(_), ..
            } => {
                return Err(AppError::Validation(
                    "The author already tagged this message as a spoiler.".into(),
                ));
            }
            ItemContent::Text { .. } => item.author.ok_or(AppError::NotFound)?,
        };
        if author == actor.id {
            return Err(AppError::Validation(
                "Tag your own message as a spoiler when you send it.".into(),
            ));
        }
        if !store::insert_spoiler_mark(&self.db, message.0, actor.id.0).await? {
            return Ok(());
        }
        self.push(
            room,
            "chat.spoiler_mark",
            &SpoilerMarkFrame {
                room,
                id: message,
                marked: true,
            },
        );
        self.events.publish(DomainEvent::SpoilerMarked {
            room,
            message,
            author,
        });
        self.hand_marks_to_moderation(author).await;
        Ok(())
    }

    /// The owner or a room moderator removes a spoiler mark (FR-11.17); the author cannot, also
    /// when they moderate the room (`Forbidden`). The mark no longer counts (FR-15.12) and an
    /// unread notice about it goes. Removing a mark that is not there is `Ok`. `Forbidden`,
    /// `NotFound` and `RateLimited` as for [`Self::mark_spoiler`].
    pub async fn unmark_spoiler(
        &self,
        actor: &Actor,
        room: RoomId,
        message: MessageId,
    ) -> Result<(), AppError> {
        self.limits.spoiler_marks.check(&actor.id.to_string())?;
        let membership = self.ensure_member(actor.id, room).await?;
        ensure_room_moderator(&membership)?;
        let item = self.message_in(room, message).await?;
        if item.author == Some(actor.id) {
            return Err(AppError::Forbidden);
        }
        if !store::delete_spoiler_mark(&self.db, message.0).await? {
            return Ok(());
        }
        self.push(
            room,
            "chat.spoiler_mark",
            &SpoilerMarkFrame {
                room,
                id: message,
                marked: false,
            },
        );
        if let Some(author) = item.author {
            self.events.publish(DomainEvent::SpoilerMarkRemoved {
                room,
                message,
                author,
            });
            self.hand_marks_to_moderation(author).await;
        }
        Ok(())
    }

    /// The timeline item `message` of `room`; `NotFound` when it is in another room or a
    /// Moderator removed it.
    async fn message_in(&self, room: RoomId, message: MessageId) -> Result<TimelineItem, AppError> {
        match store::item(&self.db, message.0).await? {
            Some(row) if row.room_id == room.0 && !row.removed => timeline_item(row),
            _ => Err(AppError::NotFound),
        }
    }

    /// Hands `author`'s counted marks to moderation (contract K6), after the mark is committed.
    /// A failure is logged: the mark is stored, and the next mark or removal sends the whole
    /// set again.
    async fn hand_marks_to_moderation(&self, author: UserId) {
        if let Err(error) = self.try_hand_marks(author).await {
            tracing::error!(%error, "could not hand the spoiler marks to moderation");
        }
    }

    async fn try_hand_marks(&self, author: UserId) -> Result<(), AppError> {
        let since = self.moderation.spoiler_marks_closed_at(author).await?;
        let rows =
            store::spoiler_marks_of(&self.db, author.0, since, SPOILER_MARKS_HANDED_MAX).await?;
        let times: Vec<MarkTime> = rows
            .iter()
            .map(|row| MarkTime {
                marker: row.marked_by.map(UserId),
                at: row.marked_at,
            })
            .collect();
        let counted = domain::counted_marks(&times);
        let counted_times: Vec<OffsetDateTime> =
            counted.iter().map(|&index| rows[index].marked_at).collect();
        let reached = domain::reaches_mark_threshold(&counted_times, OffsetDateTime::now_utc());
        let marks = counted
            .into_iter()
            .map(|index| {
                let row = &rows[index];
                SpoilerMark {
                    message: row.message_id,
                    room: RoomId(row.room_id),
                    room_name: row.room_name.clone(),
                    text: row.body.clone(),
                    marked_by: row.marked_by.map(UserId),
                    marked_at: row.marked_at,
                }
            })
            .collect();
        self.moderation.spoiler_marks(author, marks, reached).await
    }
}

/// Only the owner and the room moderators mark; a private conversation has none (FR-11.17).
fn ensure_room_moderator(membership: &Membership) -> Result<(), AppError> {
    if membership.kind == RoomKind::Direct || !membership.role.can_moderate() {
        return Err(AppError::Forbidden);
    }
    Ok(())
}
