//! Messages: history, send and delete (FR-11.8–FR-11.11, FR-11.15).

use axum::{
    Json, Router,
    extract::{
        Path, Query, State,
        rejection::{PathRejection, QueryRejection},
    },
    http::StatusCode,
    routing::{delete, get},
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
        .people(items.iter().filter_map(|item| item.author))
        .await?;
    Ok(Json(
        items
            .into_iter()
            .map(|item| MessageView::new(item, &people))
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
        (status = 422, description = "`validation`: 1 to 2,000 characters, unknown film, or blocked by the content filter"),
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
    let people = service.people(item.author).await?;
    Ok((StatusCode::CREATED, Json(MessageView::new(item, &people))))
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
