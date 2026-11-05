use axum::Router;

use crate::IdentityService;

/// OpenAPI description of the identity routes. List every handler under `paths(...)` and every
/// request/response type under `components(schemas(...))`; `services/api` merges it.
#[derive(utoipa::OpenApi)]
#[openapi()]
pub struct ApiDoc;

/// Routes of the identity area. `services/api` mounts them under `/api`.
pub fn router(service: IdentityService) -> Router {
    Router::<IdentityService>::new().with_state(service)
}
