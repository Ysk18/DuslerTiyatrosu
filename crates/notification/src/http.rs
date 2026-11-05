use axum::Router;

use crate::NotificationService;

/// Routes of the notification area. `services/api` mounts them under `/api`.
pub fn router(service: NotificationService) -> Router {
    Router::<NotificationService>::new().with_state(service)
}
