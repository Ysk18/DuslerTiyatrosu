//! `/api/conversations`: open the private conversation with a match (FR-11.12, design D16).

use axum::{Json, Router, extract::State, http::StatusCode, routing::post};
use kernel::{Actor, AppError, JsonBody};

use super::views::OpenConversationRequest;
use crate::ChatService;
use crate::domain::Membership;

pub(super) fn router() -> Router<ChatService> {
    Router::new().route("/conversations", post(open_conversation))
}

/// Opens the private conversation with a match ("Message"): the existing one (`200`), or a new
/// one with both users as members (`201`). The same room from either side.
#[utoipa::path(
    post,
    path = "/api/conversations",
    tag = "chat",
    security(("bearer" = [])),
    request_body = OpenConversationRequest,
    responses(
        (status = 200, description = "The existing conversation", body = Membership),
        (status = 201, description = "Created", body = Membership),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`: no match with this user, or the user is hidden"),
        (status = 409, description = "`conflict`: either user is in 100 rooms"),
        (status = 422, description = "`validation`: the caller's own id, or a malformed body"),
    )
)]
pub(crate) async fn open_conversation(
    State(service): State<ChatService>,
    actor: Actor,
    JsonBody(body): JsonBody<OpenConversationRequest>,
) -> Result<(StatusCode, Json<Membership>), AppError> {
    let opened = service
        .open_conversation(&actor, kernel::UserId(body.user_id))
        .await?;
    let status = if opened.created {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    };
    Ok((status, Json(opened.membership)))
}
