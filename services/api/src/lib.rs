pub mod config;
pub mod routes;

pub use routes::{HealthResponse, HealthStatus};

use axum::Router;
use sqlx::{PgPool, migrate::Migrator};
use tower_http::trace::TraceLayer;

/// Migrations from `db/migrations`, embedded at compile time.
pub static MIGRATOR: Migrator = sqlx::migrate!("../../db/migrations");

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
}

pub fn app(state: AppState) -> Router {
    Router::new()
        .nest("/api", routes::router())
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
