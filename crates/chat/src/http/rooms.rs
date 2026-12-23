//! `/api/rooms`: create, list, read, edit, join, leave and mark rooms read (FR-11.1, FR-11.2,
//! FR-11.6, FR-11.7, FR-11.14, FR-11.16).

use axum::{
    Json, Router,
    extract::{
        Path, Query, State,
        rejection::{PathRejection, QueryRejection},
    },
    http::StatusCode,
    routing::{get, post, put},
};
use kernel::{Actor, AppError, JsonBody, RoomId};

use super::params::{path, query};
use super::views::{EditRoomRequest, MyRoomView, PublicRoomView, PublicRoomsQuery};
use crate::ChatService;
use crate::domain::{Membership, NewRoom, RoomDetails};

pub(super) fn router() -> Router<ChatService> {
    Router::new()
        .route("/rooms", post(create_room))
        .route("/rooms/mine", get(my_rooms))
        .route("/rooms/public", get(public_rooms))
        .route("/rooms/{room}", get(room).patch(edit_room))
        .route("/rooms/{room}/join", post(join_public_room))
        .route("/rooms/{room}/leave", post(leave_room))
        .route("/rooms/{room}/read", post(mark_read))
        .route("/rooms/{room}/preview", get(room_preview))
        .route("/rooms/{room}/mute", put(mute_room).delete(unmute_room))
}

/// Creates a room; the caller is its owner (FR-11.1). Public rooms only for verified users
/// (FR-03.6). At most 10 rooms a day, and a user is in at most 100 rooms.
#[utoipa::path(
    post,
    path = "/api/rooms",
    tag = "chat",
    security(("bearer" = [])),
    request_body = NewRoom,
    responses(
        (status = 201, description = "Created", body = RoomDetails),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: a public room from a user without the blue tick"),
        (status = 409, description = "`conflict`: the caller is in 100 rooms"),
        (status = 422, description = "`validation`: name, description, kind, or blocked by the content filter"),
        (status = 429, description = "`rate_limited`, with `Retry-After`"),
    )
)]
pub(crate) async fn create_room(
    State(service): State<ChatService>,
    actor: Actor,
    JsonBody(new): JsonBody<NewRoom>,
) -> Result<(StatusCode, Json<RoomDetails>), AppError> {
    let room = service.create_room(&actor, new).await?;
    Ok((StatusCode::CREATED, Json(service.room(&actor, room).await?)))
}

/// The caller's open rooms and private conversations, most recently active first, with unread
/// counters (FR-11.14, FR-11.16). At most 100.
#[utoipa::path(
    get,
    path = "/api/rooms/mine",
    tag = "chat",
    security(("bearer" = [])),
    responses(
        (status = 200, description = "The caller's rooms", body = [MyRoomView]),
        (status = 401, description = "`unauthorized`"),
    )
)]
pub(crate) async fn my_rooms(
    State(service): State<ChatService>,
    actor: Actor,
) -> Result<Json<Vec<MyRoomView>>, AppError> {
    let rooms = service.my_rooms(&actor).await?;
    let people = service
        .people(
            Some(&actor),
            rooms.iter().flat_map(|room| {
                let author = room.last.as_ref().and_then(|item| item.author);
                room.other.into_iter().chain(author)
            }),
        )
        .await?;
    Ok(Json(
        rooms
            .into_iter()
            .map(|room| MyRoomView::new(room, &people))
            .collect(),
    ))
}

/// Public rooms, most members first, 20 per page (FR-11.2).
#[utoipa::path(
    get,
    path = "/api/rooms/public",
    tag = "chat",
    security(("bearer" = [])),
    params(PublicRoomsQuery),
    responses(
        (status = 200, description = "One page", body = [PublicRoomView]),
        (status = 401, description = "`unauthorized`"),
        (status = 422, description = "`validation`: `page` is not a number from 0, or `search` has over 100 characters"),
    )
)]
pub(crate) async fn public_rooms(
    State(service): State<ChatService>,
    actor: Actor,
    params: Result<Query<PublicRoomsQuery>, QueryRejection>,
) -> Result<Json<Vec<PublicRoomView>>, AppError> {
    let params = query(params)?;
    let rooms = service
        .public_rooms(params.search.as_deref(), params.page.unwrap_or(0))
        .await?;
    let people = service
        .people(Some(&actor), rooms.iter().map(|room| room.owner))
        .await?;
    Ok(Json(
        rooms
            .into_iter()
            .map(|room| PublicRoomView::new(room, &people))
            .collect(),
    ))
}

/// A room the caller is a member of. Any other room is `404` (FR-11.3).
#[utoipa::path(
    get,
    path = "/api/rooms/{room}",
    tag = "chat",
    security(("bearer" = [])),
    params(("room" = Uuid, Path, description = "Room id")),
    responses(
        (status = 200, description = "The room", body = RoomDetails),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`"),
    )
)]
pub(crate) async fn room(
    State(service): State<ChatService>,
    actor: Actor,
    room: Result<Path<RoomId>, PathRejection>,
) -> Result<Json<RoomDetails>, AppError> {
    Ok(Json(service.room(&actor, path(room)?).await?))
}

/// The owner changes the name and description (FR-11.6).
#[utoipa::path(
    patch,
    path = "/api/rooms/{room}",
    tag = "chat",
    security(("bearer" = [])),
    params(("room" = Uuid, Path, description = "Room id")),
    request_body = EditRoomRequest,
    responses(
        (status = 200, description = "Changed", body = RoomDetails),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: not the owner"),
        (status = 404, description = "`not_found`"),
        (status = 422, description = "`validation`: name or description, or blocked by the content filter"),
    )
)]
pub(crate) async fn edit_room(
    State(service): State<ChatService>,
    actor: Actor,
    room: Result<Path<RoomId>, PathRejection>,
    JsonBody(body): JsonBody<EditRoomRequest>,
) -> Result<Json<RoomDetails>, AppError> {
    let room = path(room)?;
    service
        .edit_room(&actor, room, &body.name, body.description.as_deref())
        .await?;
    Ok(Json(service.room(&actor, room).await?))
}

/// Joins a public room (FR-11.2). Joining again answers the membership. At most 30 joins an
/// hour per user, `429`.
#[utoipa::path(
    post,
    path = "/api/rooms/{room}/join",
    tag = "chat",
    security(("bearer" = [])),
    params(("room" = Uuid, Path, description = "Room id")),
    responses(
        (status = 200, description = "The caller's membership", body = Membership),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: removed from the room (FR-11.5)"),
        (status = 404, description = "`not_found`: no such public room"),
        (status = 409, description = "`conflict`: the room is full, or the caller is in 100 rooms"),
        (status = 429, description = "`rate_limited`, with `Retry-After`"),
    )
)]
pub(crate) async fn join_public_room(
    State(service): State<ChatService>,
    actor: Actor,
    room: Result<Path<RoomId>, PathRejection>,
) -> Result<Json<Membership>, AppError> {
    Ok(Json(service.join_public_room(&actor, path(room)?).await?))
}

/// Leaves a room (FR-11.7): an owner's room passes to the longest-standing room moderator, or
/// member; a public room only to a verified one, and with none it becomes private (design D18).
/// The last member's leaving closes it. A private conversation cannot be left.
#[utoipa::path(
    post,
    path = "/api/rooms/{room}/leave",
    tag = "chat",
    security(("bearer" = [])),
    params(("room" = Uuid, Path, description = "Room id")),
    responses(
        (status = 204, description = "Left"),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`"),
        (status = 422, description = "`validation`: a private conversation"),
    )
)]
pub(crate) async fn leave_room(
    State(service): State<ChatService>,
    actor: Actor,
    room: Result<Path<RoomId>, PathRejection>,
) -> Result<StatusCode, AppError> {
    service.leave_room(&actor, path(room)?).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Marks the room as read now: its unread counter goes to 0 (FR-11.14).
#[utoipa::path(
    post,
    path = "/api/rooms/{room}/read",
    // Notification's `mark_read` takes the plain name (one operation id per contract).
    operation_id = "mark_room_read",
    tag = "chat",
    security(("bearer" = [])),
    params(("room" = Uuid, Path, description = "Room id")),
    responses(
        (status = 204, description = "Marked"),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`"),
    )
)]
pub(crate) async fn mark_read(
    State(service): State<ChatService>,
    actor: Actor,
    room: Result<Path<RoomId>, PathRejection>,
) -> Result<StatusCode, AppError> {
    service.mark_read(&actor, path(room)?).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// An open public room as Discover shows it, for any logged-in user, member or not: name,
/// description, owner and member count, never messages or members (BG-CHAT-09). Every other room
/// is `404`.
#[utoipa::path(
    get,
    path = "/api/rooms/{room}/preview",
    tag = "chat",
    security(("bearer" = [])),
    params(("room" = Uuid, Path, description = "Room id")),
    responses(
        (status = 200, description = "The room as Discover shows it", body = PublicRoomView),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`: not an open public room"),
    )
)]
pub(crate) async fn room_preview(
    State(service): State<ChatService>,
    actor: Actor,
    room: Result<Path<RoomId>, PathRejection>,
) -> Result<Json<PublicRoomView>, AppError> {
    let room = service.public_room(path(room)?).await?;
    let people = service.people(Some(&actor), [room.owner]).await?;
    Ok(Json(PublicRoomView::new(room, &people)))
}

/// Mutes the room's counters for the caller (BG-CHAT-12): its unread count stays out of every
/// total, and a muted private conversation causes no message notice. Twice is fine.
#[utoipa::path(
    put,
    path = "/api/rooms/{room}/mute",
    operation_id = "mute_room",
    tag = "chat",
    security(("bearer" = [])),
    params(("room" = Uuid, Path, description = "Room id")),
    responses(
        (status = 204, description = "Muted"),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`"),
    )
)]
pub(crate) async fn mute_room(
    State(service): State<ChatService>,
    actor: Actor,
    room: Result<Path<RoomId>, PathRejection>,
) -> Result<StatusCode, AppError> {
    service.set_muted(&actor, path(room)?, true).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Unmutes the room's counters for the caller (BG-CHAT-12). Unmuting an unmuted room is fine.
#[utoipa::path(
    delete,
    path = "/api/rooms/{room}/mute",
    operation_id = "unmute_room",
    tag = "chat",
    security(("bearer" = [])),
    params(("room" = Uuid, Path, description = "Room id")),
    responses(
        (status = 204, description = "Unmuted"),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`"),
    )
)]
pub(crate) async fn unmute_room(
    State(service): State<ChatService>,
    actor: Actor,
    room: Result<Path<RoomId>, PathRejection>,
) -> Result<StatusCode, AppError> {
    service.set_muted(&actor, path(room)?, false).await?;
    Ok(StatusCode::NO_CONTENT)
}
