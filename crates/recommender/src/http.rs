use axum::Router;

use crate::RecommenderService;

/// Routes of the recommender area. `services/api` mounts them under `/api`.
pub fn router(service: RecommenderService) -> Router {
    Router::<RecommenderService>::new().with_state(service)
}
