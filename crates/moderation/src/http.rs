use axum::Router;

use crate::ModerationService;

/// OpenAPI description of the moderation routes. List every handler under `paths(...)` and every
/// request/response type under `components(schemas(...))`; `services/api` merges it.
#[derive(utoipa::OpenApi)]
#[openapi()]
pub struct ApiDoc;

/// Routes of the moderation area. `services/api` mounts them under `/api`.
pub fn router(service: ModerationService) -> Router {
    Router::<ModerationService>::new().with_state(service)
}
