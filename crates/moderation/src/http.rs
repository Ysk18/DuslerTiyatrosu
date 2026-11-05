use axum::Router;

use crate::ModerationService;

/// Routes of the moderation area. `services/api` mounts them under `/api`.
pub fn router(service: ModerationService) -> Router {
    Router::<ModerationService>::new().with_state(service)
}
