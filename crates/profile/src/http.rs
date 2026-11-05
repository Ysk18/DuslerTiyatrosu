use axum::Router;

use crate::ProfileService;

/// Routes of the profile area. `services/api` mounts them under `/api`.
pub fn router(service: ProfileService) -> Router {
    Router::<ProfileService>::new().with_state(service)
}
