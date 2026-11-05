use axum::Router;

use crate::CatalogService;

/// Routes of the catalog area. `services/api` mounts them under `/api`.
pub fn router(service: CatalogService) -> Router {
    Router::<CatalogService>::new().with_state(service)
}
