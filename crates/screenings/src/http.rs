use axum::Router;

use crate::ScreeningsService;

/// Routes of the screenings area. `services/api` mounts them under `/api`.
pub fn router(service: ScreeningsService) -> Router {
    Router::<ScreeningsService>::new().with_state(service)
}
