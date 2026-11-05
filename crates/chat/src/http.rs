use axum::Router;

use crate::ChatService;

/// Routes of the chat area. `services/api` mounts them under `/api`.
pub fn router(service: ChatService) -> Router {
    Router::<ChatService>::new().with_state(service)
}
