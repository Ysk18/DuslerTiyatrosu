//! HTTP routes of the recommender area (T-10). `services/api` mounts them under `/api`. Handlers
//! only translate HTTP to use cases; every rule lives in the service.

use axum::{
    Json, Router,
    extract::{Path, State},
    routing::get,
};
use kernel::{Actor, AppError, FilmId};
use serde::Serialize;
use utoipa::ToSchema;

use crate::{FallbackReason, RecommendationSource, Recommendations, RecommenderService};

/// OpenAPI description of the recommender routes. List every handler under `paths(...)` and every
/// request/response type under `components(schemas(...))`; `services/api` merges it.
#[derive(utoipa::OpenApi)]
#[openapi(
    paths(for_you, also_liked),
    components(schemas(Recommendations, RecommendationSource, FallbackReason, AlsoLikedFilms))
)]
pub struct ApiDoc;

/// Routes of the recommender area. `services/api` mounts them under `/api`.
pub fn router(service: RecommenderService) -> Router {
    Router::new()
        .route("/recommendations/for-you", get(for_you))
        .route(
            "/recommendations/films/{film_id}/also-liked",
            get(also_liked),
        )
        .with_state(service)
}

/// "People who liked this also liked" (FR-10.2): film ids only, best first.
#[derive(Debug, Serialize, ToSchema)]
pub struct AlsoLikedFilms {
    #[schema(value_type = Vec<i64>)]
    pub films: Vec<FilmId>,
}

/// The caller's "For you" list (FR-10.1, UC-10.1): film ids, best first, at most 20. With too
/// few ratings, or while the engine cannot answer, popular films the caller has not watched
/// (FR-10.4); `reason` says why.
#[utoipa::path(
    get,
    path = "/api/recommendations/for-you",
    tag = "recommendations",
    security(("bearer" = [])),
    responses(
        (status = 200, description = "The list; film details come from the catalog routes", body = Recommendations),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`account_suspended`"),
    )
)]
pub(crate) async fn for_you(
    State(service): State<RecommenderService>,
    actor: Actor,
) -> Result<Json<Recommendations>, AppError> {
    Ok(Json(service.for_you(&actor).await?))
}

/// Films that people who rated `film_id` highly also rated highly (FR-10.2), at most 20. The same
/// list for every viewer; login is optional. Empty before the first model and for a film
/// without enough raters.
#[utoipa::path(
    get,
    path = "/api/recommendations/films/{film_id}/also-liked",
    tag = "recommendations",
    params(("film_id" = i64, Path, description = "TMDB movie id")),
    responses(
        (status = 200, description = "The list; film details come from the catalog routes", body = AlsoLikedFilms),
        (status = 401, description = "`unauthorized`: an invalid token (no token is fine)"),
        (status = 404, description = "`not_found`: not a film id"),
    )
)]
pub(crate) async fn also_liked(
    State(service): State<RecommenderService>,
    // Optional login: an invalid token is still `401`, so a client refreshes it.
    _actor: Option<Actor>,
    Path(film_id): Path<String>,
) -> Result<Json<AlsoLikedFilms>, AppError> {
    // Parsed here, so a malformed id answers the usual error body (`404`), not axum's text.
    // TMDB ids are positive. Temporary: any other unknown film gets an empty list until catalog
    // offers a film lookup (plan part 6).
    let film = film_id
        .parse::<i64>()
        .ok()
        .filter(|id| *id > 0)
        .map(FilmId)
        .ok_or(AppError::NotFound)?;
    let films = service.also_liked(film).await?;
    Ok(Json(AlsoLikedFilms { films }))
}
