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

/// The generated Dart client accepts only the first success status of an operation, so a second
/// one reaches the app as an error: the first "Message" to a match answered `201` and failed.
#[test]
fn every_operation_has_at_most_one_success_status() {
    let doc = serde_json::to_value(api::openapi::document()).unwrap();
    let mut several = Vec::new();
    for (path, operations) in doc["paths"].as_object().unwrap() {
        for (method, operation) in operations.as_object().unwrap() {
            let Some(responses) = operation["responses"].as_object() else {
                continue;
            };
            let success: Vec<_> = responses.keys().filter(|s| s.starts_with('2')).collect();
            if success.len() > 1 {
                several.push(format!("{method} {path}: {success:?}"));
            }
        }
    }
    assert!(several.is_empty(), "{several:#?}");
}

fn test_state(db: sqlx::PgPool) -> AppState {
    AppState::new(
        db,
        identity::testing::test_config(),
        std::sync::Arc::new(identity::mail::MemoryMailer::default()),
    )
}

/// `merge` keeps the first schema of a name and drops the others silently, so two areas
/// defining different types under one name would leave one area's routes pointing at the other's
/// type (the clients are generated from it). A shared name must mean the same definition.
#[test]
fn no_two_areas_define_a_schema_name_differently() {
    use std::collections::BTreeMap;
    use utoipa::OpenApi;

    let areas = [
        ("identity", identity::ApiDoc::openapi()),
        ("catalog", catalog::ApiDoc::openapi()),
        ("profile", profile::ApiDoc::openapi()),
        ("moderation", moderation::ApiDoc::openapi()),
        ("recommender", recommender::ApiDoc::openapi()),
        ("notification", notification::ApiDoc::openapi()),
        ("chat", chat::ApiDoc::openapi()),
        ("screenings", screenings::ApiDoc::openapi()),
    ];
    let mut seen: BTreeMap<String, (&str, serde_json::Value)> = BTreeMap::new();
    let mut clashes = Vec::new();
    for (area, doc) in &areas {
        let Some(components) = &doc.components else {
            continue;
        };
        for (name, schema) in &components.schemas {
            let schema = serde_json::to_value(schema).unwrap();
            match seen.get(name) {
                Some((first, earlier)) if *earlier != schema => {
                    clashes.push(format!("{name}: {first} and {area}"));
                }
                Some(_) => {}
                None => {
                    seen.insert(name.clone(), (area, schema));
                }
            }
        }
    }
    assert!(
        clashes.is_empty(),
        "schema names defined differently: {clashes:?}"
    );
}
