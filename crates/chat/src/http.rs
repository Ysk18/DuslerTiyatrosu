use axum::Router;

use crate::ChatService;

/// OpenAPI description of the chat routes. List every handler under `paths(...)` and every
/// request/response type under `components(schemas(...))`; `services/api` merges it.
#[derive(utoipa::OpenApi)]
#[openapi()]
pub struct ApiDoc;

/// Routes of the chat area. `services/api` mounts them under `/api`.
pub fn router(service: ChatService) -> Router {
    Router::<ChatService>::new().with_state(service)
}
