use axum::{Json, Router, response::Html, routing::get};
use utoipa::OpenApi;

use crate::routes::{HealthResponse, HealthStatus};

#[derive(OpenApi)]
#[openapi(
    info(
        title = "Solaris API",
        description = "REST API of the Solaris social film platform.",
        license(name = "Private course project")
    ),
    paths(crate::routes::health::health),
    components(schemas(HealthResponse, HealthStatus))
)]
struct SystemDoc;

/// The full OpenAPI document: system routes plus every area crate's `ApiDoc`.
///
/// `contracts/openapi.json` is generated from this (`yarn api:generate`), and the TypeScript
/// and Dart clients are generated from that file.
pub fn document() -> utoipa::openapi::OpenApi {
    let mut doc = SystemDoc::openapi();
    for area in [
        identity::ApiDoc::openapi(),
        catalog::ApiDoc::openapi(),
        profile::ApiDoc::openapi(),
        moderation::ApiDoc::openapi(),
        recommender::ApiDoc::openapi(),
        notification::ApiDoc::openapi(),
        chat::ApiDoc::openapi(),
        screenings::ApiDoc::openapi(),
    ] {
        doc.merge(area);
    }
    doc
}

/// `/openapi.json` and a Swagger UI at `/docs` (both under `/api`).
pub fn router() -> Router {
    Router::new()
        .route("/openapi.json", get(|| async { Json(document()) }))
        .route("/docs", get(|| async { Html(SWAGGER_UI) }))
}

const SWAGGER_UI: &str = r##"<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <title>Solaris API</title>
  <link rel="stylesheet" href="https://unpkg.com/swagger-ui-dist@5.32.15/swagger-ui.css">
</head>
<body>
  <div id="swagger-ui"></div>
  <script src="https://unpkg.com/swagger-ui-dist@5.32.15/swagger-ui-bundle.js"></script>
  <script>SwaggerUIBundle({ url: "/api/openapi.json", dom_id: "#swagger-ui" });</script>
</body>
</html>"##;
