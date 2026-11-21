use api::AppState;
use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use sqlx::PgPool;
use tower::ServiceExt;

async fn get(db: PgPool, uri: &str) -> (StatusCode, Vec<u8>) {
    let response = api::app(test_state(db))
        .oneshot(Request::get(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let body = response.into_body().collect().await.unwrap().to_bytes();
    (status, body.to_vec())
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn serves_the_openapi_document(db: PgPool) {
    let (status, body) = get(db, "/api/openapi.json").await;

    assert_eq!(status, StatusCode::OK);
    let doc: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert!(doc["paths"]["/api/health"]["get"].is_object());
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn serves_the_swagger_ui(db: PgPool) {
    let (status, body) = get(db, "/api/docs").await;

    assert_eq!(status, StatusCode::OK);
    assert!(
        String::from_utf8(body)
            .unwrap()
            .contains("/api/openapi.json")
    );
}

#[test]
fn committed_contract_matches_the_code() {
    let committed: serde_json::Value =
        serde_json::from_str(include_str!("../../../contracts/openapi.json")).unwrap();
    let current = serde_json::to_value(api::openapi::document()).unwrap();
    assert_eq!(
        committed, current,
        "contracts/openapi.json is outdated: run `yarn api:generate`"
    );
}

fn test_state(db: sqlx::PgPool) -> AppState {
    AppState::new(
        db,
        identity::testing::test_config(),
        std::sync::Arc::new(identity::mail::MemoryMailer::default()),
    )
}
