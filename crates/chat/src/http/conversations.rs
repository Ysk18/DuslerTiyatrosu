//! `/api/conversations`: open the private conversation with a match (FR-11.12, design D16).

use axum::{Json, Router, extract::State, routing::post};
use kernel::{Actor, AppError, JsonBody};

use super::views::{OpenConversationRequest, OpenedConversationView};
use crate::ChatService;

pub(super) fn router() -> Router<ChatService> {
    Router::new().route("/conversations", post(open_conversation))
}

/// Opens the private conversation with a match ("Message"): the existing one, or a new one with
/// both users as members (`created: true`). The same room from either side.
#[utoipa::path(
    post,
    path = "/api/conversations",
    tag = "chat",
    security(("bearer" = [])),
    request_body = OpenConversationRequest,
    responses(
        (status = 200, description = "The conversation; `created` says whether this call made it", body = OpenedConversationView),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`: no match with this user, or the user is hidden"),
        (status = 409, description = "`conflict`: either user already has 200 private conversations"),
        (status = 422, description = "`validation`: the caller's own id, or a malformed body"),
    )
)]
pub(crate) async fn open_conversation(
    State(service): State<ChatService>,
    actor: Actor,
    JsonBody(body): JsonBody<OpenConversationRequest>,
) -> Result<Json<OpenedConversationView>, AppError> {
    let opened = service
        .open_conversation(&actor, kernel::UserId(body.user_id))
        .await?;
    Ok(Json(OpenedConversationView {
        room: opened.membership.room,
        kind: opened.membership.kind,
        role: opened.membership.role,
        created: opened.created,
    }))
}
