use api::{AppState, HealthResponse, HealthStatus};
use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use sqlx::PgPool;
use tower::ServiceExt;

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn health_reports_ok_when_database_is_reachable(db: PgPool) {
    let response = api::app(AppState::new(db))
        .oneshot(Request::get("/api/health").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = response.into_body().collect().await.unwrap().to_bytes();
    let health: HealthResponse = serde_json::from_slice(&body).unwrap();
    assert_eq!(health.status, HealthStatus::Ok);
    assert_eq!(health.database, HealthStatus::Ok);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn health_reports_unavailable_when_database_is_down(db: PgPool) {
    db.close().await;

    let response = api::app(AppState::new(db))
        .oneshot(Request::get("/api/health").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
}
