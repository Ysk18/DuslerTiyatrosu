use axum::Router;

use crate::RecommenderService;

/// OpenAPI description of the recommender routes. List every handler under `paths(...)` and every
/// request/response type under `components(schemas(...))`; `services/api` merges it.
#[derive(utoipa::OpenApi)]
#[openapi()]
pub struct ApiDoc;

/// Routes of the recommender area. `services/api` mounts them under `/api`.
pub fn router(service: RecommenderService) -> Router {
    Router::<RecommenderService>::new().with_state(service)
}
