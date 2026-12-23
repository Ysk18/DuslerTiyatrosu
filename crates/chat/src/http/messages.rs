//! Messages: history, send, delete and spoiler marks (FR-11.8–FR-11.11, FR-11.15, FR-11.17).

use axum::{
    Json, Router,
    extract::{
        Path, Query, State,
        rejection::{PathRejection, QueryRejection},
    },
    http::StatusCode,
    routing::{delete, get, put},
};
use kernel::{Actor, AppError, JsonBody, MessageId, RoomId};

use super::params::{path, query};
use super::views::{HistoryQuery, MessageView};
use crate::ChatService;
use crate::domain::NewMessage;

pub(super) fn router() -> Router<ChatService> {
    Router::new()
        .route("/rooms/{room}/messages", get(history).post(send))
        .route("/rooms/{room}/messages/{message}", delete(delete_message))
        .route(
            "/rooms/{room}/messages/{message}/spoiler-mark",
            put(mark_spoiler).delete(unmark_spoiler),
        )
}

/// The 50 newest timeline items before `before`, newest first: messages, "message deleted" and
/// Movie Night / Film Event cards (FR-11.9, FR-11.15).
#[utoipa::path(
    get,
    path = "/api/rooms/{room}/messages",
    // `history` is the admin user history's (identity); generated clients need unique names.
    operation_id = "room_history",
    tag = "chat",
    security(("bearer" = [])),
    params(("room" = Uuid, Path, description = "Room id"), HistoryQuery),
    responses(
        (status = 200, description = "One page", body = [MessageView]),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`"),
        (status = 422, description = "`validation`: `before` is not a message id"),
    )
)]
pub(crate) async fn history(
    State(service): State<ChatService>,
    actor: Actor,
    room: Result<Path<RoomId>, PathRejection>,
    params: Result<Query<HistoryQuery>, QueryRejection>,
) -> Result<Json<Vec<MessageView>>, AppError> {
    let (room, params) = (path(room)?, query(params)?);
    let items = service.history(&actor, room, params.before).await?;
    let people = service
        .people(Some(&actor), items.iter().flat_map(|item| item.people()))
        .await?;
    let hidden = service.hidden_authors(&actor).await?;
    Ok(Json(
        items
            .into_iter()
            .map(|item| MessageView::new(item, &people, &hidden))
            .collect(),
    ))
}

/// Sends a message, optionally tagged as a spoiler (FR-11.8, FR-11.11). The text passes the
/// content filter; the members get it live as `chat.message`. At most 30 a minute.
#[utoipa::path(
    post,
    path = "/api/rooms/{room}/messages",
    tag = "chat",
    security(("bearer" = [])),
    params(("room" = Uuid, Path, description = "Room id")),
    request_body = NewMessage,
    responses(
        (status = 201, description = "Stored and sent", body = MessageView),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`"),
        (status = 422, description = "`validation`: 1 to 2,000 characters, unknown film, blocked by the content filter, or the message to reply to cannot be replied to"),
        (status = 429, description = "`rate_limited`, with `Retry-After`"),
    )
)]
pub(crate) async fn send(
    State(service): State<ChatService>,
    actor: Actor,
    room: Result<Path<RoomId>, PathRejection>,
    JsonBody(message): JsonBody<NewMessage>,
) -> Result<(StatusCode, Json<MessageView>), AppError> {
    let item = service.send(&actor, path(room)?, message).await?;
    let people = service.people(Some(&actor), item.people()).await?;
    let hidden = service.hidden_authors(&actor).await?;
    let view = MessageView::new(item, &people, &hidden);
    Ok((StatusCode::CREATED, Json(view)))
}

/// Deletes a message: the author their own, the owner and room moderators any (FR-11.10). It
/// stays in the timeline as "message deleted".
#[utoipa::path(
    delete,
    path = "/api/rooms/{room}/messages/{message}",
    tag = "chat",
    security(("bearer" = [])),
    params(
        ("room" = Uuid, Path, description = "Room id"),
        ("message" = Uuid, Path, description = "Message id"),
    ),
    responses(
        (status = 204, description = "Deleted, or it already was"),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: someone else's message"),
        (status = 404, description = "`not_found`"),
        (status = 422, description = "`validation`: a card (it goes with its night or event)"),
    )
)]
pub(crate) async fn delete_message(
    State(service): State<ChatService>,
    actor: Actor,
    ids: Result<Path<(RoomId, MessageId)>, PathRejection>,
) -> Result<StatusCode, AppError> {
    let (room, message) = path(ids)?;
    service.delete_message(&actor, room, message).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// The owner or a room moderator marks someone else's message as a spoiler instead of deleting
/// it (FR-11.17): every reader sees it hidden, without a film title, and the author is told. The
/// members get `chat.spoiler_mark` live. Repeated marks of one author put them in the moderator
/// queue (FR-15.12).
#[utoipa::path(
    put,
    path = "/api/rooms/{room}/messages/{message}/spoiler-mark",
    tag = "chat",
    security(("bearer" = [])),
    params(
        ("room" = Uuid, Path, description = "Room id"),
        ("message" = Uuid, Path, description = "Message id"),
    ),
    responses(
        (status = 204, description = "Marked, or it already was"),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: not the owner or a room moderator, or a private conversation"),
        (status = 404, description = "`not_found`"),
        (status = 422, description = "`validation`: one's own message, a card, a deleted message, or one the author already tagged"),
        (status = 429, description = "`rate_limited`, with `Retry-After`: 30 marks set or removed an hour"),
    )
)]
pub(crate) async fn mark_spoiler(
    State(service): State<ChatService>,
    actor: Actor,
    ids: Result<Path<(RoomId, MessageId)>, PathRejection>,
) -> Result<StatusCode, AppError> {
    let (room, message) = path(ids)?;
    service.mark_spoiler(&actor, room, message).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// The owner or a room moderator removes a spoiler mark (FR-11.17); the author cannot.
#[utoipa::path(
    delete,
    path = "/api/rooms/{room}/messages/{message}/spoiler-mark",
    tag = "chat",
    security(("bearer" = [])),
    params(
        ("room" = Uuid, Path, description = "Room id"),
        ("message" = Uuid, Path, description = "Message id"),
    ),
    responses(
        (status = 204, description = "Removed, or there was none"),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: not the owner or a room moderator, or a private conversation"),
        (status = 404, description = "`not_found`"),
        (status = 429, description = "`rate_limited`, with `Retry-After`: 30 marks set or removed an hour"),
    )
)]
pub(crate) async fn unmark_spoiler(
    State(service): State<ChatService>,
    actor: Actor,
    ids: Result<Path<(RoomId, MessageId)>, PathRejection>,
) -> Result<StatusCode, AppError> {
    let (room, message) = path(ids)?;
    service.unmark_spoiler(&actor, room, message).await?;
    Ok(StatusCode::NO_CONTENT)
}
