//! Every operation marked `security(("bearer" = []))` refuses a request without a token
//! (identity auth spec §10.3; SEC-01). A handler that forgets to take `Actor` fails here.

use std::sync::Arc;

use api::AppState;
use axum::{
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use sqlx::PgPool;
use tower::ServiceExt;
use utoipa::openapi::path::HttpMethod;

fn method(method: &HttpMethod) -> Method {
    match method {
        HttpMethod::Get => Method::GET,
        HttpMethod::Post => Method::POST,
        HttpMethod::Put => Method::PUT,
        HttpMethod::Patch => Method::PATCH,
        HttpMethod::Delete => Method::DELETE,
        HttpMethod::Head => Method::HEAD,
        HttpMethod::Options => Method::OPTIONS,
        HttpMethod::Trace => Method::TRACE,
    }
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn every_bearer_route_rejects_requests_without_a_token(db: PgPool) {
    let state = AppState::new(
        db,
        identity::testing::test_config(),
        Arc::new(identity::mail::MemoryMailer::default()),
    );
    let doc = api::openapi::document();
    assert!(
        doc.components
            .as_ref()
            .unwrap()
            .security_schemes
            .contains_key("bearer"),
        "the bearer scheme is registered"
    );

    let mut checked = Vec::new();
    for (path, item) in &doc.paths.paths {
        let operations = [
            (HttpMethod::Get, &item.get),
            (HttpMethod::Post, &item.post),
            (HttpMethod::Put, &item.put),
            (HttpMethod::Patch, &item.patch),
            (HttpMethod::Delete, &item.delete),
        ];
        for (http_method, operation) in operations {
            let Some(operation) = operation else { continue };
            let bearer = operation.security.as_ref().is_some_and(|requirements| {
                requirements.iter().any(|requirement| {
                    serde_json::to_value(requirement)
                        .unwrap()
                        .get("bearer")
                        .is_some()
                })
            });
            if !bearer {
                continue;
            }
            let uri = path
                .split('/')
                .map(|segment| {
                    if segment.starts_with('{') {
                        uuid::Uuid::nil().to_string()
                    } else {
                        segment.to_owned()
                    }
                })
                .collect::<Vec<_>>()
                .join("/");
            let mut request = Request::builder().method(method(&http_method)).uri(&uri);
            let body = if operation.request_body.is_some() {
                request = request.header(header::CONTENT_TYPE, "application/json");
                Body::from("{}")
            } else {
                Body::empty()
            };
            let response = api::app(state.clone())
                .oneshot(request.body(body).unwrap())
                .await
                .unwrap();
            assert_eq!(
                response.status(),
                StatusCode::UNAUTHORIZED,
                "{} {path} must answer 401 without a token",
                method(&http_method)
            );
            checked.push(format!("{} {path}", method(&http_method)));
        }
    }
    assert!(
        checked.iter().any(|op| op == "GET /api/auth/me"),
        "checked: {checked:?}"
    );
}
