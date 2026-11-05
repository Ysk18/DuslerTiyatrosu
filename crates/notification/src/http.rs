use axum::Router;

use crate::NotificationService;

/// OpenAPI description of the notification routes. List every handler under `paths(...)` and every
/// request/response type under `components(schemas(...))`; `services/api` merges it.
#[derive(utoipa::OpenApi)]
#[openapi()]
pub struct ApiDoc;

/// Routes of the notification area. `services/api` mounts them under `/api`.
pub fn router(service: NotificationService) -> Router {
    Router::<NotificationService>::new().with_state(service)
}
