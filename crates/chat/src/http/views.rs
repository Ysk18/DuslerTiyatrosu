//! Answers of the chat routes that name users (FR-03.4, design D15) and the request bodies and
//! queries that are not domain types.

use kernel::{MessageId, RoomId};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

use crate::domain::{
    ChatUser, ItemContent, MyRoom, PublicRoom, RoomCard, RoomCardSchema, RoomKind, RoomRole,
    Spoiler, TimelineItem,
};
use crate::service::People;

/// A row of the public room list (FR-11.2), most members first.
#[derive(Serialize, ToSchema)]
pub(crate) struct PublicRoomView {
    #[schema(value_type = uuid::Uuid)]
    id: RoomId,
    name: String,
    description: Option<String>,
    /// `null` only while the owner's account is being deleted.
    owner: Option<ChatUser>,
    members: i64,
}

impl PublicRoomView {
    pub(super) fn new(room: PublicRoom, people: &People) -> Self {
        Self {
            id: room.id,
            name: room.name,
            description: room.description,
            owner: people.get(room.owner),
            members: room.members,
        }
    }
}

/// A row of the caller's own room list, with the unread counter (FR-11.14, FR-11.16).
#[derive(Serialize, ToSchema)]
pub(crate) struct MyRoomView {
    #[schema(value_type = uuid::Uuid)]
    id: RoomId,
    kind: RoomKind,
    /// `null` for a private conversation: show `other` instead.
    name: Option<String>,
    /// The other user of a private conversation.
    other: Option<ChatUser>,
    role: RoomRole,
    members: i64,
    unread: i64,
}

impl MyRoomView {
    pub(super) fn new(room: MyRoom, people: &People) -> Self {
        Self {
            id: room.id,
            kind: room.kind,
            name: room.name,
            other: room.other.and_then(|other| people.get(other)),
            role: room.role,
            members: room.members,
            unread: room.unread,
        }
    }
}

/// A member and their role (FR-11.16).
#[derive(Serialize, ToSchema)]
pub(crate) struct MemberView {
    pub(super) user: ChatUser,
    pub(super) role: RoomRole,
}

/// One item of the room timeline (FR-11.9, FR-11.15). `kind` says which fields are there: `body`
/// (and maybe `spoiler`) for `text`, `card` for `card`, neither for `deleted`. The live frame
/// `chat.message` has the same fields with `author` as a user id; the client names it from the
/// member list. Flat rather than a `oneOf`, which the Dart client generator cannot read.
#[derive(Serialize, ToSchema)]
pub(crate) struct MessageView {
    #[schema(value_type = uuid::Uuid)]
    id: MessageId,
    #[schema(value_type = uuid::Uuid)]
    room: RoomId,
    /// `null` only for a card whose creator deleted their account.
    author: Option<ChatUser>,
    /// RFC 3339 UTC.
    created_at: String,
    kind: ItemKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    body: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    spoiler: Option<Spoiler>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Option<RoomCardSchema>)]
    card: Option<RoomCard>,
    /// Only Moderators and Admins see removed messages, with `removed: true` (FR-15.6).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    removed: bool,
}

impl MessageView {
    pub(super) fn new(item: TimelineItem, people: &People) -> Self {
        let (kind, body, spoiler, card) = match item.content {
            ItemContent::Text { body, spoiler } => (ItemKind::Text, Some(body), spoiler, None),
            ItemContent::Deleted => (ItemKind::Deleted, None, None, None),
            ItemContent::Card { card } => (ItemKind::Card, None, None, Some(card)),
        };
        Self {
            id: item.id,
            room: item.room,
            author: item.author.and_then(|author| people.get(author)),
            created_at: item.created_at,
            kind,
            body,
            spoiler,
            card,
            removed: item.removed,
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

#[derive(Deserialize, ToSchema)]
pub(crate) struct EditRoomRequest {
    pub(super) name: String,
    pub(super) description: Option<String>,
}

#[derive(Deserialize, ToSchema)]
pub(crate) struct SetRoleRequest {
    /// `moderator` or `member`; the owner role passes only when the owner leaves.
    pub(super) role: RoomRole,
}

#[derive(Deserialize, ToSchema)]
pub(crate) struct JoinWithCodeRequest {
    /// The 8-character code, in any case.
    pub(super) code: String,
}

#[derive(Deserialize, ToSchema)]
pub(crate) struct OpenConversationRequest {
    /// The match to talk to.
    pub(super) user_id: uuid::Uuid,
}

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub(crate) struct PublicRoomsQuery {
    /// Part of the room name, ignoring case; at most 100 characters.
    pub(super) search: Option<String>,
    /// From 0; 20 rooms per page.
    pub(super) page: Option<u32>,
}

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub(crate) struct PageQuery {
    /// From 0; 50 per page.
    pub(super) page: Option<u32>,
}

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub(crate) struct HistoryQuery {
    /// The id of the oldest item seen: the next page holds the 50 items before it.
    #[param(value_type = Option<uuid::Uuid>)]
    pub(super) before: Option<MessageId>,
}
