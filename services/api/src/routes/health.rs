use axum::{Json, Router, extract::State, http::StatusCode, routing::get};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::AppState;

#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HealthResponse {
    pub status: HealthStatus,
    pub database: HealthStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum HealthStatus {
    Ok,
    Unavailable,
}

pub fn router() -> Router<AppState> {
    Router::new().route("/health", get(health))
}

async fn health(State(state): State<AppState>) -> (StatusCode, Json<HealthResponse>) {
    let database = match sqlx::query("SELECT 1").execute(&state.db).await {
        Ok(_) => HealthStatus::Ok,
        Err(error) => {
            tracing::warn!(%error, "database health check failed");
            HealthStatus::Unavailable
        }
    };

    let (code, status) = match database {
        HealthStatus::Ok => (StatusCode::OK, HealthStatus::Ok),
        HealthStatus::Unavailable => (StatusCode::SERVICE_UNAVAILABLE, HealthStatus::Unavailable),
    };

    (code, Json(HealthResponse { status, database }))
}
