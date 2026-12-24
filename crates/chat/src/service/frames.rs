//! The data of chat's live frames (`{"type": ..., "data": ...}` on `/ws`, design D17). Every
//! frame goes to `Topic::Room`; each type is a schema in the contract, so the web and Flutter
//! clients get generated types:
//!
//! | `type`                 | `data`             |
//! | ---------------------- | ------------------ |
//! | `chat.message`         | `MessageView`      |
//! | `chat.message_deleted` | `MessageGoneFrame` |
//! | `chat.message_removed` | `MessageGoneFrame` |
//! | `chat.spoiler_mark`    | `SpoilerMarkFrame` |
//! | `chat.member_left`     | `MemberLeftFrame`  |
//! | `chat.room_closed`     | `RoomClosedFrame`  |
//! | `chat.room_changed`    | `RoomChangedFrame` |

use kernel::{MessageId, RoomId, UserId};
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use super::People;
use crate::domain::{
    self, ChatUser, ItemContent, Reply, RoomCard, RoomCardSchema, Spoiler, TimelineItem,
};

/// One item of the room timeline (FR-11.9, FR-11.15), and the data of the `chat.message` frame.
/// `kind` says which fields are there: `body` (and maybe `spoiler` and `spoiler_marked`) for
/// `text`, `card` for `card`, neither for `deleted`. Flat rather than a `oneOf`, which the Dart client generator
/// cannot read.
#[derive(Serialize, ToSchema)]
pub(crate) struct MessageView {
    #[schema(value_type = uuid::Uuid)]
    pub(crate) id: MessageId,
    #[schema(value_type = uuid::Uuid)]
    room: RoomId,
    /// `null` only for a card whose creator deleted their account.
    pub(crate) author: Option<ChatUser>,
    /// RFC 3339 UTC.
    pub(crate) created_at: String,
    pub(crate) kind: ItemKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    body: Option<String>,
    /// Hide the text until the reader asks for it: the author's tag (FR-11.11), or a room
    /// moderator's mark (FR-11.17), which names no film.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) spoiler: Option<Spoiler>,
    /// The owner or a room moderator marked it as a spoiler (FR-11.17): show "Marked as
    /// spoiler". Only they can remove the mark, not the author.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    spoiler_marked: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Option<RoomCardSchema>)]
    pub(crate) card: Option<RoomCard>,
    /// Only Moderators and Admins see removed messages, with `removed: true` (FR-15.6).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    removed: bool,
    /// The message this one answers, as the reader may see it now (BG-CHAT-11).
    #[serde(skip_serializing_if = "Option::is_none")]
    reply_to: Option<ReplyView>,
    /// The reader blocked the author and sees it only because they own or moderate the room
    /// (SR-16): the apps show it collapsed, with the room's actions. Absent otherwise, also when
    /// the author blocked the reader.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    from_blocked: bool,
}

/// The message a reply quotes, as the reader may see it now (BG-CHAT-11).
#[derive(Serialize, ToSchema)]
pub(crate) struct ReplyView {
    #[schema(value_type = uuid::Uuid)]
    id: MessageId,
    state: ReplyState,
    /// `null` unless `state` is `text`, and for a card's creator who deleted their account.
    author: Option<ChatUser>,
    /// `text` only and not a spoiler: the first 140 characters (as `LastMessageView`).
    #[serde(skip_serializing_if = "Option::is_none")]
    preview: Option<String>,
    /// The quoted text is a spoiler (tag or mark): show "Spoiler", no preview.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    spoiler: bool,
}

/// How a quoted message reads.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub(crate) enum ReplyState {
    Text,
    /// Deleted by its author or a room moderator: "Message deleted".
    Deleted,
    /// Removed by moderation, or its author is hidden from the reader (block, suspension):
    /// "This message is unavailable". No author, no text.
    Unavailable,
}

impl ReplyView {
    /// `hidden`: the authors the reader does not see. Only a quote in the state `text` carries
    /// anything of the message.
    fn new(reply: Reply, people: &People, hidden: &[Uuid]) -> Self {
        let hidden_author = reply
            .author
            .is_some_and(|author| hidden.contains(&author.0));
        let state = if reply.removed || hidden_author {
            ReplyState::Unavailable
        } else if reply.deleted {
            ReplyState::Deleted
        } else {
            ReplyState::Text
        };
        let shown = matches!(state, ReplyState::Text);
        Self {
            id: reply.id,
            state,
            author: reply
                .author
                .filter(|_| shown)
                .and_then(|author| people.get(author)),
            preview: reply
                .body
                .filter(|_| shown && !reply.spoiler)
                .map(|body| domain::preview(&body)),
            spoiler: shown && reply.spoiler,
        }
    }
}

impl MessageView {
    /// `item` as one reader sees it: `people` names its users for them and `hidden` are the authors
    /// they do not see (`ChatService::hidden_authors`), whose words a quote must not repeat.
    pub(crate) fn new(item: TimelineItem, people: &People, hidden: &[Uuid]) -> Self {
        let (kind, body, spoiler, marked, card) = match item.content {
            ItemContent::Text {
                body,
                spoiler,
                marked,
            } => {
                let spoiler = spoiler.or(marked.then_some(Spoiler { film: None }));
                (ItemKind::Text, Some(body), spoiler, marked, None)
            }
            ItemContent::Deleted => (ItemKind::Deleted, None, None, false, None),
            ItemContent::Card { card } => (ItemKind::Card, None, None, false, Some(card)),
        };
        Self {
            id: item.id,
            room: item.room,
            author: item.author.and_then(|author| people.get(author)),
            created_at: item.created_at,
            kind,
            body,
            spoiler,
            spoiler_marked: marked,
            card,
            removed: item.removed,
            reply_to: item
                .reply
                .map(|reply| ReplyView::new(reply, people, hidden)),
            from_blocked: item.from_blocked,
        }
    }
}

/// What a timeline item is.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub(crate) enum ItemKind {
    Text,
    /// "Message deleted" (FR-11.10): the text is gone.
    Deleted,
    /// A Movie Night or Film Event card (FR-11.15).
    Card,
}

/// `chat.message_deleted` (the author or a room moderator deleted it: show "Message deleted",
/// FR-11.10) and `chat.message_removed` (a Moderator removed it: drop it, FR-15.6).
#[derive(Serialize, ToSchema)]
pub(crate) struct MessageGoneFrame {
    #[schema(value_type = uuid::Uuid)]
    pub(crate) room: RoomId,
    #[schema(value_type = uuid::Uuid)]
    pub(crate) id: MessageId,
}

/// `chat.spoiler_mark`: the owner or a room moderator marked message `id` as a spoiler, or
/// removed the mark (FR-11.17). Hide or show the text and the "Marked as spoiler" label.
#[derive(Serialize, ToSchema)]
pub(crate) struct SpoilerMarkFrame {
    #[schema(value_type = uuid::Uuid)]
    pub(crate) room: RoomId,
    #[schema(value_type = uuid::Uuid)]
    pub(crate) id: MessageId,
    pub(crate) marked: bool,
}

/// `chat.member_left`: `user` left or was removed. Sent before that user's own sockets leave the
/// room, so their other devices and the removed user learn it too (FR-11.5).
#[derive(Serialize, ToSchema)]
pub(crate) struct MemberLeftFrame {
    #[schema(value_type = uuid::Uuid)]
    pub(crate) room: RoomId,
    #[schema(value_type = uuid::Uuid)]
    pub(crate) user: UserId,
    /// The new owner when the owner left; otherwise `null`.
    #[schema(value_type = Option<uuid::Uuid>)]
    pub(crate) owner: Option<UserId>,
}

/// `chat.room_closed`: a Moderator removed the room, or its last member left (FR-15.6).
#[derive(Serialize, ToSchema)]
pub(crate) struct RoomClosedFrame {
    #[schema(value_type = uuid::Uuid)]
    pub(crate) room: RoomId,
}

/// `chat.room_changed`: somebody joined, a member's room role changed, or the room got a new
/// name or description (#466); to the two sides of a new block only, for the rooms they share
/// (SEC-CHAT-16). It names nothing else, so it shows no member more than the member list does
/// (SR-45) and does not tell a block: read the room, and an open member list, again.
#[derive(Serialize, ToSchema)]
pub(crate) struct RoomChangedFrame {
    #[schema(value_type = uuid::Uuid)]
    pub(crate) room: RoomId,
}
