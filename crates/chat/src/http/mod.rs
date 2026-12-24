//! HTTP routes of the chat area (backend design D12–D15). `services/api` mounts them under
//! `/api`. Handlers only translate HTTP to use cases; every rule lives in the service.

use axum::Router;

use crate::ChatService;

pub(crate) mod conversations;
pub(crate) mod members;
pub(crate) mod messages;
mod params;
pub(crate) mod rooms;
pub(crate) mod views;

/// OpenAPI description of the chat routes. List every handler under `paths(...)` and every
/// request/response type under `components(schemas(...))`; `services/api` merges it.
#[derive(utoipa::OpenApi)]
#[openapi(
    paths(
        rooms::create_room,
        rooms::my_rooms,
        rooms::public_rooms,
        rooms::room,
        rooms::edit_room,
        rooms::join_public_room,
        rooms::leave_room,
        rooms::mark_read,
        rooms::room_preview,
        rooms::mute_room,
        rooms::unmute_room,
        members::members,
        members::remove_member,
        members::set_room_role,
        members::removals,
        members::lift_removal,
        members::create_invite,
        members::invites,
        members::revoke_invite,
        members::earlier_invites,
        members::join_with_code,
        messages::history,
        messages::send,
        messages::delete_message,
        messages::mark_spoiler,
        messages::unmark_spoiler,
        conversations::open_conversation,
    ),
    components(schemas(
        crate::NewRoom,
        crate::RoomDetails,
        crate::RoomKind,
        crate::RoomRole,
        crate::Membership,
        crate::Invite,
        crate::EarlierInvite,
        crate::InviteEnd,
        crate::ChatUser,
        crate::NewMessage,
        crate::Spoiler,
        crate::domain::RoomCardSchema,
        crate::domain::RoomCardKind,
        views::PublicRoomView,
        views::MyRoomView,
        views::LastMessageView,
        views::MemberView,
        views::RemovalView,
        views::OpenedConversationView,
        views::MessageView,
        views::ReplyView,
        views::ReplyState,
        views::ItemKind,
        crate::service::MessageGoneFrame,
        crate::service::SpoilerMarkFrame,
        crate::service::MemberLeftFrame,
        crate::service::RoomClosedFrame,
        crate::service::RoomChangedFrame,
        views::EditRoomRequest,
        views::SetRoleRequest,
        views::JoinWithCodeRequest,
        views::OpenConversationRequest,
    )),
    tags((name = "chat", description = "Rooms, members, invite codes, messages and private conversations (T-11)"))
)]
pub struct ApiDoc;

/// Routes of the chat area. `services/api` mounts them under `/api`.
pub fn router(service: ChatService) -> Router {
    Router::new()
        .merge(rooms::router())
        .merge(members::router())
        .merge(messages::router())
        .merge(conversations::router())
        .with_state(service)
}
