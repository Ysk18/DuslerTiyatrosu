//! Answers of the chat routes that name users (FR-03.4, design D15) and the request bodies and
//! queries that are not domain types.

use kernel::{MessageId, RoomId};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

use crate::domain::{
    ChatUser, MyRoom, PublicRoom, RoomCard, RoomKind, RoomRole, Spoiler, TimelineItem,
};
use crate::service::People;
pub(crate) use crate::service::{ItemKind, MessageView, ReplyState, ReplyView};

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
    /// The newest item of the room the caller can see; `null` for a room without one.
    last_message: Option<LastMessageView>,
    /// The caller muted this room's counters: leave it out of every total.
    muted: bool,
}

/// The newest item of a room as the room list shows it (BG-CHAT-10).
#[derive(Serialize, ToSchema)]
pub(crate) struct LastMessageView {
    #[schema(value_type = uuid::Uuid)]
    id: MessageId,
    /// `null` only for a card whose creator deleted their account.
    author: Option<ChatUser>,
    /// RFC 3339 UTC.
    created_at: String,
    kind: ItemKind,
    /// A text message that is not a spoiler: its first 140 characters, line breaks as spaces.
    #[serde(skip_serializing_if = "Option::is_none")]
    preview: Option<String>,
    /// As in `MessageView`: the author's tag or a room moderator's mark; no preview then.
    #[serde(skip_serializing_if = "Option::is_none")]
    spoiler: Option<Spoiler>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Option<crate::domain::RoomCardSchema>)]
    card: Option<RoomCard>,
}

impl LastMessageView {
    fn new(item: TimelineItem, people: &People) -> Self {
        let preview = item.content.preview();
        // The row shows no quote, so there are no hidden authors to keep out of it.
        let item = MessageView::new(
            TimelineItem {
                reply: None,
                ..item
            },
            people,
            &[],
        );
        Self {
            id: item.id,
            author: item.author,
            created_at: item.created_at,
            kind: item.kind,
            preview,
            spoiler: item.spoiler,
            card: item.card,
        }
    }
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
            last_message: room.last.map(|item| LastMessageView::new(item, people)),
            muted: room.muted,
        }
    }
}

/// A member and their role (FR-11.16).
#[derive(Serialize, ToSchema)]
pub(crate) struct MemberView {
    pub(super) user: ChatUser,
    pub(super) role: RoomRole,
    /// RFC 3339 UTC: when the member joined the room.
    pub(super) joined_at: String,
}

/// A user removed from the room (FR-11.5; BG-CHAT-07).
#[derive(Serialize, ToSchema)]
pub(crate) struct RemovalView {
    pub(super) user: ChatUser,
    /// RFC 3339 UTC.
    pub(super) removed_at: String,
    /// Who removed them; `null` after that account was deleted (then `removed_by_name` stays).
    pub(super) removed_by: Option<ChatUser>,
    /// The remover's username when they removed them (ADR 0020 snapshot); `null` only for
    /// removals made before this field existed whose remover's account was already gone.
    pub(super) removed_by_name: Option<String>,
}

/// The caller's membership of the private conversation, and whether this call created it.
#[derive(Serialize, ToSchema)]
pub(crate) struct OpenedConversationView {
    #[schema(value_type = uuid::Uuid)]
    pub(super) room: RoomId,
    /// Always `direct`.
    pub(super) kind: RoomKind,
    /// Always `member`.
    pub(super) role: RoomRole,
    /// `true`: this call created the conversation; `false`: it existed.
    pub(super) created: bool,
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
