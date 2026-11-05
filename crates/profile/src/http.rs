use axum::Router;

use crate::ProfileService;

/// OpenAPI description of the profile routes. List every handler under `paths(...)` and every
/// request/response type under `components(schemas(...))`; `services/api` merges it.
#[derive(utoipa::OpenApi)]
#[openapi()]
pub struct ApiDoc;

/// Routes of the profile area. `services/api` mounts them under `/api`.
pub fn router(service: ProfileService) -> Router {
    Router::<ProfileService>::new().with_state(service)
}
