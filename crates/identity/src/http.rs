use axum::Router;

use crate::IdentityService;

/// Routes of the identity area. `services/api` mounts them under `/api`.
pub fn router(service: IdentityService) -> Router {
    Router::<IdentityService>::new().with_state(service)
}
