pub(crate) mod health;

use axum::Router;

use crate::AppState;

pub use health::{HealthResponse, HealthStatus};

pub fn router() -> Router<AppState> {
    Router::new().merge(health::router())
}
