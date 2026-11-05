use axum::Router;

use crate::ScreeningsService;

/// OpenAPI description of the screenings routes. List every handler under `paths(...)` and every
/// request/response type under `components(schemas(...))`; `services/api` merges it.
#[derive(utoipa::OpenApi)]
#[openapi()]
pub struct ApiDoc;

/// Routes of the screenings area. `services/api` mounts them under `/api`.
pub fn router(service: ScreeningsService) -> Router {
    Router::<ScreeningsService>::new().with_state(service)
}
