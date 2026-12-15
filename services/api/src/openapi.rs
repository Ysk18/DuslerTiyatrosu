use axum::{Json, Router, response::Html, routing::get};
use utoipa::{
    Modify, OpenApi,
    openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme},
};

use crate::routes::{HealthResponse, HealthStatus};

#[derive(OpenApi)]
#[openapi(
    info(
        title = "Solaris API",
        // The page's introduction; `docs/api.md` is the full guide (WBS-18.5).
        description = include_str!("openapi_intro.md"),
        license(name = "Private course project")
    ),
    tags(
        (name = "auth", description = "Accounts, sessions and tokens: register, verify, log in, refresh, log out, passwords, account deletion, the live connection ticket and the web hand-off."),
        (name = "users", description = "The caller's username, country, privacy settings and blocks."),
        (name = "catalog", description = "Films, people, genres and Coming Soon, from TMDB and cached. No login needed."),
        (name = "profile", description = "Cinemas: the lobby, diary, ratings, reviews, watchlist, shelves, lists, photos and yearly statistics."),
        (name = "recommendations", description = "\"For you\" and \"People who liked this also liked\"."),
        (name = "moderation", description = "Reports from users, and the queue for moderators and admins."),
        (name = "system", description = "Health of the API and its database.")
    ),
    paths(crate::routes::health::health),
    components(schemas(HealthResponse, HealthStatus)),
    modifiers(&BearerScheme)
)]
struct SystemDoc;

/// The `bearer` scheme that protected operations reference with `security(("bearer" = []))`:
/// Swagger UI shows a lock and an "Authorize" button for them.
struct BearerScheme;

impl Modify for BearerScheme {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        let components = openapi.components.get_or_insert_with(Default::default);
        components.add_security_scheme(
            "bearer",
            SecurityScheme::Http(
                HttpBuilder::new()
                    .scheme(HttpAuthScheme::Bearer)
                    .bearer_format("JWT")
                    .description(Some("Access token from login or refresh (15 minutes)."))
                    .build(),
            ),
        );
    }
}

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

/// A new version needs new hashes (and the version in `infra/caddy/Caddyfile`):
/// `curl -fsSL <url> | openssl dgst -sha384 -binary | base64`.
const SWAGGER_UI: &str = r##"<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <title>Solaris API</title>
  <link rel="stylesheet" href="https://unpkg.com/swagger-ui-dist@5.32.15/swagger-ui.css" integrity="sha384-fgyWYkUAamzuI8mJFu/xpRP0JWCJRwkwUwsYDoOYVHUJ8NQE5cENn8ib3ppwFFSX" crossorigin="anonymous">
</head>
<body>
  <div id="swagger-ui"></div>
  <script src="https://unpkg.com/swagger-ui-dist@5.32.15/swagger-ui-bundle.js" integrity="sha384-m7zaGj7MPzU+G4lz2eyy73GxK9bbRDr9bB2CSdj8wodg2wu/Wnt6wsoLP3JD+RS9" crossorigin="anonymous"></script>
  <script>SwaggerUIBundle({ url: "/api/openapi.json", dom_id: "#swagger-ui" });</script>
</body>
</html>"##;

#[cfg(test)]
mod tests {
    use super::SWAGGER_UI;

    /// The page shares the web app's origin, so a changed file at unpkg could act as the user
    /// (SEC-OPS-06). The browser refuses a file that does not match its hash.
    #[test]
    fn every_file_from_the_cdn_has_an_integrity_hash() {
        let files: Vec<&str> = SWAGGER_UI
            .lines()
            .filter(|line| line.contains("https://"))
            .collect();
        assert_eq!(files.len(), 2, "{files:?}");
        for file in files {
            assert!(file.contains(r#" integrity="sha384-"#), "{file}");
            assert!(file.contains(r#" crossorigin="anonymous""#), "{file}");
        }
    }
}
