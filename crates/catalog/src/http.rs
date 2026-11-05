use axum::Router;

use crate::CatalogService;

/// OpenAPI description of the catalog routes. List every handler under `paths(...)` and every
/// request/response type under `components(schemas(...))`; `services/api` merges it.
#[derive(utoipa::OpenApi)]
#[openapi()]
pub struct ApiDoc;

/// Routes of the catalog area. `services/api` mounts them under `/api`.
pub fn router(service: CatalogService) -> Router {
    Router::<CatalogService>::new().with_state(service)
}
