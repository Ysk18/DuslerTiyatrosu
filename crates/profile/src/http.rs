//! HTTP routes of the profile area (design `docs/superpowers/specs/2026-11-26-profile-api-design.md`).
//! `services/api` mounts them under `/api`. Handlers only translate HTTP to use cases.
//!
//! - Own data (`Actor`): ratings, watchlist, diary entries, reviews, favorites, photo, display
//!   name and bio. Every write counts against the per-user write limit first (SEC-PROF-01).
//! - Visiting (`Option<Actor>`): the lobby, diary and watchlist of a username, behind identity's
//!   privacy check; hidden or unknown is `404`.
//!
//! Axum's `Path` and `Query` rejections are plain text, so they are mapped to `AppError` here:
//! a bad id is `404`, a bad query `422`.

use axum::{
    Json, Router,
    body::Body,
    extract::{
        DefaultBodyLimit, Path, Query, State,
        rejection::{PathRejection, QueryRejection},
    },
    http::{HeaderMap, StatusCode, header},
    response::IntoResponse,
    routing::{get, put},
};
use http_body_util::{BodyExt, LengthLimitError, Limited};
use kernel::{Actor, AppError, FilmId, JsonBody};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::{
    About, DiaryItem, EntryChange, EntryView, FilmCard, FilmReviews, FilmState, FilmStateItem,
    ListSummary, ListTexts, ListView, Lobby, LobbySections, LogFilm, Page, ProfileService,
    ShelfFilm, ShelfSort, TopRatedFilm, WatchlistSort, YearStats,
};
use crate::{PHOTO_MAX_BYTES, domain::photo::too_large};

/// OpenAPI description of the profile routes. List every handler under `paths(...)` and every
/// request/response type under `components(schemas(...))`; `services/api` merges it.
#[derive(utoipa::OpenApi)]
#[openapi(
    paths(
        rate,
        remove_rating,
        add_to_watchlist,
        remove_from_watchlist,
        log_film,
        edit_entry,
        delete_entry,
        restore_entry,
        entry_view,
        write_review,
        delete_review,
        set_favorites,
        set_about,
        film_state,
        film_states,
        watched_films,
        lobby,
        set_photo,
        remove_photo,
        photo,
        diary,
        diary_months,
        shelves,
        watchlist,
        stats,
        film_reviews,
        create_list,
        change_list,
        delete_list,
        add_to_list,
        replace_list_films,
        remove_from_list,
        move_list_film,
        reorder_list,
        list,
        lists,
    ),
    components(schemas(
        RateRequest,
        LogFilmRequest,
        EditEntryRequest,
        FavoritesRequest,
        AboutRequest,
        AboutDto,
        LoggedEntry,
        ReviewRequest,
        ReviewDto,
        FilmStateDto,
        FilmStateItemDto,
        FilmStatesDto,
        WatchedFilmsDto,
        ProfileFilmCard,
        ProfilePersonDto,
        LobbyDto,
        LobbySectionsDto,
        PhotoFile,
        PhotoSaved,
        DiaryEntryDto,
        DiaryEntryViewDto,
        DiaryPageDto,
        DiaryMonthsDto,
        WatchlistPageDto,
        YearStatsDto,
        TopRatedFilmDto,
        MonthCountDto,
        RatingCountDto,
        GenreCountDto,
        DirectorCountDto,
        FilmReviewDto,
        FilmReviewsDto,
        RatingBucketDto,
        ShelfFilmDto,
        ShelvesPageDto,
        ListRequest,
        CreatedList,
        AddFilmRequest,
        ListFilmsRequest,
        ListPositionRequest,
        ListOrderRequest,
        ListDto,
        ListOwnerDto,
        ListSummaryDto,
        ListsPageDto,
    ))
)]
pub struct ApiDoc;

/// Routes of the profile area. `services/api` mounts them under `/api`.
pub fn router(service: ProfileService) -> Router {
    Router::new()
        .route("/ratings/{film_id}", put(rate).delete(remove_rating))
        .route(
            "/watchlist/{film_id}",
            put(add_to_watchlist).delete(remove_from_watchlist),
        )
        .route("/diary", axum::routing::post(log_film))
        .route(
            "/diary/{entry_id}",
            get(entry_view).put(edit_entry).delete(delete_entry),
        )
        .route(
            "/diary/{entry_id}/restore",
            axum::routing::post(restore_entry),
        )
        .route(
            "/diary/{entry_id}/review",
            put(write_review).delete(delete_review),
        )
        .route("/profiles/me/favorites", put(set_favorites))
        .route("/profiles/me/about", put(set_about))
        .route("/profiles/me/films", get(film_states))
        .route("/profiles/me/films/{film_id}", get(film_state))
        .route("/profiles/me/watched", get(watched_films))
        .route(
            "/profiles/me/photo",
            // `set_photo` reads its `Body` itself with this cap (SR-13); the layer keeps the
            // route's limit for anything that extracts the body.
            put(set_photo)
                .delete(remove_photo)
                .layer(DefaultBodyLimit::max(PHOTO_MAX_BYTES)),
        )
        .route("/profiles/{username}", get(lobby))
        .route("/profiles/{username}/photo", get(photo))
        .route("/profiles/{username}/diary", get(diary))
        .route("/profiles/{username}/diary/months", get(diary_months))
        .route("/profiles/{username}/shelves", get(shelves))
        .route("/profiles/{username}/watchlist", get(watchlist))
        .route("/profiles/{username}/stats", get(stats))
        .route("/films/{film_id}/reviews", get(film_reviews))
        .route("/profiles/{username}/lists", get(lists))
        .route("/lists", axum::routing::post(create_list))
        .route(
            "/lists/{list_id}",
            get(list).put(change_list).delete(delete_list),
        )
        .route(
            "/lists/{list_id}/films",
            axum::routing::post(add_to_list).put(replace_list_films),
        )
        .route(
            "/lists/{list_id}/films/{film_id}/position",
            put(move_list_film),
        )
        .route(
            "/lists/{list_id}/films/{film_id}",
            axum::routing::delete(remove_from_list),
        )
        .route("/lists/{list_id}/order", put(reorder_list))
        .with_state(service)
}

type FilmPath = Result<Path<i64>, PathRejection>;
type EntryPath = Result<Path<Uuid>, PathRejection>;

/// A film id from the path; anything else is an unknown film.
fn film(path: FilmPath) -> Result<FilmId, AppError> {
    let Path(id) = path.map_err(|_| AppError::NotFound)?;
    Ok(FilmId(id))
}

fn entry(path: EntryPath) -> Result<Uuid, AppError> {
    let Path(id) = path.map_err(|_| AppError::NotFound)?;
    Ok(id)
}

fn bad_query(_: QueryRejection) -> AppError {
    AppError::Validation(
        "Use whole numbers for `year`, `month` (1–12) and `page` (1–100).".to_owned(),
    )
}

// ---------------------------------------------------------------------------------------------
// Own data
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Deserialize, ToSchema)]
pub struct RateRequest {
    /// 0.5 to 5 in half-star steps.
    #[schema(example = 4.5)]
    stars: f32,
}

/// Sets the caller's current rating of a film (FR-08.2).
#[utoipa::path(
    put,
    path = "/api/ratings/{film_id}",
    tag = "profile",
    security(("bearer" = [])),
    params(("film_id" = i64, Path, description = "TMDB movie id")),
    request_body = RateRequest,
    responses(
        (status = 204, description = "Rated"),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`: not a film in the catalogue"),
        (status = 422, description = "`validation`: not 0.5–5 stars in half-star steps"),
        (status = 429, description = "`rate_limited`"),
    )
)]
pub(crate) async fn rate(
    State(service): State<ProfileService>,
    actor: Actor,
    film_id: FilmPath,
    JsonBody(body): JsonBody<RateRequest>,
) -> Result<StatusCode, AppError> {
    service.check_write_limit(actor.id)?;
    service.rate(actor.id, film(film_id)?, body.stars).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Removes the caller's rating of a film; removing none is fine (FR-08.4).
#[utoipa::path(
    delete,
    path = "/api/ratings/{film_id}",
    tag = "profile",
    security(("bearer" = [])),
    params(("film_id" = i64, Path, description = "TMDB movie id")),
    responses(
        (status = 204, description = "No rating now"),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`: not a film id"),
        (status = 429, description = "`rate_limited`"),
    )
)]
pub(crate) async fn remove_rating(
    State(service): State<ProfileService>,
    actor: Actor,
    film_id: FilmPath,
) -> Result<StatusCode, AppError> {
    service.check_write_limit(actor.id)?;
    service.remove_rating(actor.id, film(film_id)?).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Adds a film to the caller's watchlist; adding it again is fine (FR-08.6).
#[utoipa::path(
    put,
    path = "/api/watchlist/{film_id}",
    tag = "profile",
    security(("bearer" = [])),
    params(("film_id" = i64, Path, description = "TMDB movie id")),
    responses(
        (status = 204, description = "On the watchlist"),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`: not a film in the catalogue"),
        (status = 429, description = "`rate_limited`"),
    )
)]
pub(crate) async fn add_to_watchlist(
    State(service): State<ProfileService>,
    actor: Actor,
    film_id: FilmPath,
) -> Result<StatusCode, AppError> {
    service.check_write_limit(actor.id)?;
    service.add_to_watchlist(actor.id, film(film_id)?).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Takes a film off the caller's watchlist; removing one that is not there is fine.
#[utoipa::path(
    delete,
    path = "/api/watchlist/{film_id}",
    tag = "profile",
    security(("bearer" = [])),
    params(("film_id" = i64, Path, description = "TMDB movie id")),
    responses(
        (status = 204, description = "Not on the watchlist now"),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`: not a film id"),
        (status = 429, description = "`rate_limited`"),
    )
)]
pub(crate) async fn remove_from_watchlist(
    State(service): State<ProfileService>,
    actor: Actor,
    film_id: FilmPath,
) -> Result<StatusCode, AppError> {
    service.check_write_limit(actor.id)?;
    service
        .remove_from_watchlist(actor.id, film(film_id)?)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct LogFilmRequest {
    film_id: i64,
    /// `YYYY-MM-DD`: today by default in the app, never later than tomorrow in UTC.
    #[schema(format = Date, example = "2026-11-26")]
    watched_on: String,
    /// 0.5 to 5 in half-star steps; it also becomes the current rating.
    rating: Option<f32>,
    #[serde(default)]
    rewatch: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct LoggedEntry {
    id: Uuid,
}

/// Logs a viewing in the caller's diary (FR-08.1); the film leaves the watchlist (FR-08.6).
#[utoipa::path(
    post,
    path = "/api/diary",
    tag = "profile",
    security(("bearer" = [])),
    request_body = LogFilmRequest,
    responses(
        (status = 201, description = "Logged", body = LoggedEntry),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`: not a film in the catalogue"),
        (status = 422, description = "`validation`: bad rating or watch date"),
        (status = 429, description = "`rate_limited`"),
    )
)]
pub(crate) async fn log_film(
    State(service): State<ProfileService>,
    actor: Actor,
    JsonBody(body): JsonBody<LogFilmRequest>,
) -> Result<(StatusCode, Json<LoggedEntry>), AppError> {
    service.check_write_limit(actor.id)?;
    let id = service
        .log_film(
            actor.id,
            LogFilm {
                film: FilmId(body.film_id),
                watched_on: body.watched_on,
                rating: body.rating,
                rewatch: body.rewatch,
            },
        )
        .await?;
    Ok((StatusCode::CREATED, Json(LoggedEntry { id })))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct EditEntryRequest {
    #[schema(format = Date, example = "2026-11-26")]
    watched_on: String,
    rating: Option<f32>,
    #[serde(default)]
    rewatch: bool,
}

/// Changes one of the caller's diary entries (FR-08.4). The film of an entry does not change.
#[utoipa::path(
    put,
    path = "/api/diary/{entry_id}",
    tag = "profile",
    security(("bearer" = [])),
    params(("entry_id" = Uuid, Path, description = "Diary entry id")),
    request_body = EditEntryRequest,
    responses(
        (status = 204, description = "Changed"),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`: no such entry of the caller"),
        (status = 422, description = "`validation`: bad rating or watch date"),
        (status = 429, description = "`rate_limited`"),
    )
)]
pub(crate) async fn edit_entry(
    State(service): State<ProfileService>,
    actor: Actor,
    entry_id: EntryPath,
    JsonBody(body): JsonBody<EditEntryRequest>,
) -> Result<StatusCode, AppError> {
    service.check_write_limit(actor.id)?;
    service
        .edit_entry(
            actor.id,
            entry(entry_id)?,
            EntryChange {
                watched_on: body.watched_on,
                rating: body.rating,
                rewatch: body.rewatch,
            },
        )
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Deletes one of the caller's diary entries (FR-08.4); the current rating stays. Undo with
/// `POST …/restore` within 10 minutes.
#[utoipa::path(
    delete,
    path = "/api/diary/{entry_id}",
    tag = "profile",
    security(("bearer" = [])),
    params(("entry_id" = Uuid, Path, description = "Diary entry id")),
    responses(
        (status = 204, description = "Deleted"),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`: no such entry of the caller"),
        (status = 429, description = "`rate_limited`"),
    )
)]
pub(crate) async fn delete_entry(
    State(service): State<ProfileService>,
    actor: Actor,
    entry_id: EntryPath,
) -> Result<StatusCode, AppError> {
    service.check_write_limit(actor.id)?;
    service.delete_entry(actor.id, entry(entry_id)?).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Brings back one of the caller's diary entries deleted in the last 10 minutes, with the same id
/// and its review (W-DIARY-03, M-DIARY-04; BG-PROF-14).
#[utoipa::path(
    post,
    path = "/api/diary/{entry_id}/restore",
    tag = "profile",
    security(("bearer" = [])),
    params(("entry_id" = Uuid, Path, description = "Diary entry id")),
    responses(
        (status = 204, description = "Restored"),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`: no entry of the caller deleted in the last 10 minutes"),
        (status = 429, description = "`rate_limited`"),
    )
)]
pub(crate) async fn restore_entry(
    State(service): State<ProfileService>,
    actor: Actor,
    entry_id: EntryPath,
) -> Result<StatusCode, AppError> {
    service.check_write_limit(actor.id)?;
    service.restore_entry(actor.id, entry(entry_id)?).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// One diary entry with its owner (M-DIARY-03, M-DIARY-02, W-DIARY-03; BG-PROF-15).
#[derive(Debug, Serialize, ToSchema)]
pub struct DiaryEntryViewDto {
    /// The diary's owner; their cinema is `GET /api/profiles/{username}`.
    owner_id: Uuid,
    username: String,
    entry: DiaryEntryDto,
}

impl From<EntryView> for DiaryEntryViewDto {
    fn from(view: EntryView) -> Self {
        Self {
            owner_id: view.owner.0,
            username: view.username,
            entry: view.item.into(),
        }
    }
}

/// One diary entry by id, as the caller may see it (BG-PROF-15). Login is optional.
#[utoipa::path(
    get,
    path = "/api/diary/{entry_id}",
    tag = "profile",
    params(("entry_id" = Uuid, Path, description = "Diary entry id")),
    responses(
        (status = 200, description = "The entry and its owner", body = DiaryEntryViewDto),
        (status = 401, description = "`unauthorized`: an invalid token (no token is fine)"),
        (status = 404, description = "`not_found`: no such entry, or the owner's diary is hidden"),
    )
)]
pub(crate) async fn entry_view(
    State(service): State<ProfileService>,
    actor: Option<Actor>,
    entry_id: EntryPath,
) -> Result<Json<DiaryEntryViewDto>, AppError> {
    let view = service
        .visible_entry(actor.as_ref(), entry(entry_id)?)
        .await?;
    Ok(Json(view.into()))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ReviewRequest {
    /// 1 to 5000 characters after trimming; it passes the content filter.
    text: String,
    /// Contains spoilers: readers see it only after choosing to show it.
    #[serde(default)]
    spoiler: bool,
}

/// Writes or replaces the review of one of the caller's diary entries (FR-08.3).
#[utoipa::path(
    put,
    path = "/api/diary/{entry_id}/review",
    tag = "profile",
    security(("bearer" = [])),
    params(("entry_id" = Uuid, Path, description = "Diary entry id")),
    request_body = ReviewRequest,
    responses(
        (status = 204, description = "Saved"),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`: no such entry of the caller"),
        (status = 409, description = "`conflict`: a moderator removed this review"),
        (status = 422, description = "`validation`: empty, over 5000 characters, or blocked by the content filter"),
        (status = 429, description = "`rate_limited`"),
    )
)]
pub(crate) async fn write_review(
    State(service): State<ProfileService>,
    actor: Actor,
    entry_id: EntryPath,
    JsonBody(body): JsonBody<ReviewRequest>,
) -> Result<StatusCode, AppError> {
    service.check_write_limit(actor.id)?;
    service
        .write_review(actor.id, entry(entry_id)?, &body.text, body.spoiler)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Deletes the review of one of the caller's diary entries; an entry without one is fine.
#[utoipa::path(
    delete,
    path = "/api/diary/{entry_id}/review",
    tag = "profile",
    security(("bearer" = [])),
    params(("entry_id" = Uuid, Path, description = "Diary entry id")),
    responses(
        (status = 204, description = "No review now"),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`: no such entry of the caller"),
        (status = 429, description = "`rate_limited`"),
    )
)]
pub(crate) async fn delete_review(
    State(service): State<ProfileService>,
    actor: Actor,
    entry_id: EntryPath,
) -> Result<StatusCode, AppError> {
    service.check_write_limit(actor.id)?;
    service.delete_review(actor.id, entry(entry_id)?).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct FavoritesRequest {
    /// The whole new list in order: at most four films, none twice.
    films: Vec<i64>,
}

/// Replaces the caller's favorite films (FR-07.2): add, reorder and remove all send the list.
#[utoipa::path(
    put,
    path = "/api/profiles/me/favorites",
    tag = "profile",
    security(("bearer" = [])),
    request_body = FavoritesRequest,
    responses(
        (status = 204, description = "Saved"),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`: a film is not in the catalogue"),
        (status = 422, description = "`validation`: more than four films, or one twice"),
        (status = 429, description = "`rate_limited`"),
    )
)]
pub(crate) async fn set_favorites(
    State(service): State<ProfileService>,
    actor: Actor,
    JsonBody(body): JsonBody<FavoritesRequest>,
) -> Result<StatusCode, AppError> {
    service.check_write_limit(actor.id)?;
    let films: Vec<FilmId> = body.films.into_iter().map(FilmId).collect();
    service.set_favorites(actor.id, &films).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AboutRequest {
    /// 1–50 characters on one line after trimming; `null` or blank removes it.
    #[serde(default)]
    display_name: Option<String>,
    /// At most 300 characters, line breaks allowed; `null` or blank removes the bio.
    #[serde(default)]
    bio: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AboutDto {
    /// As stored: without surrounding spaces; `null`: no display name (show the username).
    display_name: Option<String>,
    /// `null`: no bio.
    bio: Option<String>,
}

impl From<About> for AboutDto {
    fn from(about: About) -> Self {
        Self {
            display_name: about.display_name,
            bio: about.bio,
        }
    }
}

/// Sets the caller's display name and bio (FR-07.3), replacing both. They pass the content
/// filter first; a refusal stores nothing and keeps the previous texts.
#[utoipa::path(
    put,
    path = "/api/profiles/me/about",
    tag = "profile",
    security(("bearer" = [])),
    request_body = AboutRequest,
    responses(
        (status = 200, description = "Saved; the texts as the lobby shows them", body = AboutDto),
        (status = 401, description = "`unauthorized`"),
        (status = 422, description = "`validation`: an empty or too long display name, a too long bio, special characters, or a text the content filter blocks"),
        (status = 429, description = "`rate_limited`"),
    )
)]
pub(crate) async fn set_about(
    State(service): State<ProfileService>,
    actor: Actor,
    JsonBody(body): JsonBody<AboutRequest>,
) -> Result<Json<AboutDto>, AppError> {
    service.check_write_limit(actor.id)?;
    let about = service
        .set_about(actor.id, body.display_name.as_deref(), body.bio.as_deref())
        .await?;
    Ok(Json(about.into()))
}

#[derive(Debug, Serialize, ToSchema)]
pub struct FilmStateDto {
    /// The caller's current rating in stars.
    rating: Option<f32>,
    on_watchlist: bool,
    /// The caller has logged this film before: a new log is a rewatch (UC-08.1 A2).
    logged: bool,
    /// Diary entries of this film.
    viewings: u32,
    /// The latest watch date (`YYYY-MM-DD`); `null` without viewings.
    #[schema(format = Date)]
    last_watched: Option<String>,
    /// The diary entry of that latest viewing (diary order); `null` without viewings.
    last_entry_id: Option<Uuid>,
    /// The caller's lists (not removed by moderation) that hold the film, newest list first.
    lists: Vec<Uuid>,
}

impl From<FilmState> for FilmStateDto {
    fn from(state: FilmState) -> Self {
        Self {
            rating: state.rating,
            on_watchlist: state.on_watchlist,
            logged: state.logged,
            viewings: state.viewings,
            last_watched: state.last_watched,
            last_entry_id: state.last_entry_id,
            lists: state.lists,
        }
    }
}

/// The caller's rating of a film, whether it is on their watchlist and whether they logged it
/// before, for a film page and the Log dialog.
#[utoipa::path(
    get,
    path = "/api/profiles/me/films/{film_id}",
    tag = "profile",
    security(("bearer" = [])),
    params(("film_id" = i64, Path, description = "TMDB movie id")),
    responses(
        (status = 200, description = "The caller's state of the film", body = FilmStateDto),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`: not a film id"),
    )
)]
pub(crate) async fn film_state(
    State(service): State<ProfileService>,
    actor: Actor,
    film_id: FilmPath,
) -> Result<Json<FilmStateDto>, AppError> {
    let state = service.film_state(actor.id, film(film_id)?).await?;
    Ok(Json(state.into()))
}

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct FilmIdsQuery {
    /// Comma-separated TMDB ids, 1–100 of them, each a positive whole number.
    ids: Option<String>,
}

/// The caller's state of one of many films.
#[derive(Debug, Serialize, ToSchema)]
pub struct FilmStateItemDto {
    film_id: i64,
    /// The caller's current rating in stars.
    rating: Option<f32>,
    on_watchlist: bool,
    /// Diary entries of this film ("Watched 2×").
    viewings: u32,
    /// Rated or logged: what "watched" means everywhere (recommender D10).
    watched: bool,
}

impl From<FilmStateItem> for FilmStateItemDto {
    fn from(item: FilmStateItem) -> Self {
        Self {
            film_id: item.film.0,
            rating: item.rating,
            on_watchlist: item.on_watchlist,
            viewings: item.viewings,
            watched: item.watched,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct FilmStatesDto {
    /// One item per distinct requested id, in the request's order.
    films: Vec<FilmStateItemDto>,
}

/// The caller's state of many films at once, for search results, a filmography and Coming Soon
/// (SEARCH-02, PERSON-01, SOON-01; BG-PROF-09). Ids that are not films answer empty states.
#[utoipa::path(
    get,
    path = "/api/profiles/me/films",
    tag = "profile",
    security(("bearer" = [])),
    params(FilmIdsQuery),
    responses(
        (status = 200, description = "The caller's state of each film", body = FilmStatesDto),
        (status = 401, description = "`unauthorized`"),
        (status = 422, description = "`validation`: missing, empty, more than 100, non-numeric or non-positive ids"),
    )
)]
pub(crate) async fn film_states(
    State(service): State<ProfileService>,
    actor: Actor,
    query: Result<Query<FilmIdsQuery>, QueryRejection>,
) -> Result<Json<FilmStatesDto>, AppError> {
    let Query(query) = query.map_err(|_| {
        AppError::Validation("Send 1–100 film ids, separated by commas.".to_owned())
    })?;
    let films = crate::domain::film_ids(query.ids.as_deref())?;
    let states = service.film_states(actor.id, &films).await?;
    Ok(Json(FilmStatesDto {
        films: states.into_iter().map(Into::into).collect(),
    }))
}

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct WatchedQuery {
    /// TMDB movie ids, comma-separated (`27205,157336`), 1 to 600.
    films: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct WatchedFilmsDto {
    /// The films asked about that the caller rated or logged.
    films: Vec<i64>,
}

/// Which of the given films the caller watched (rated or logged), for the marks on a person's
/// filmography.
#[utoipa::path(
    get,
    path = "/api/profiles/me/watched",
    tag = "profile",
    security(("bearer" = [])),
    params(WatchedQuery),
    responses(
        (status = 200, description = "The watched ones", body = WatchedFilmsDto),
        (status = 401, description = "`unauthorized`"),
        (status = 422, description = "`validation`: no film ids, a bad one, or too many"),
    )
)]
pub(crate) async fn watched_films(
    State(service): State<ProfileService>,
    actor: Actor,
    Query(query): Query<WatchedQuery>,
) -> Result<Json<WatchedFilmsDto>, AppError> {
    let films = query
        .films
        .unwrap_or_default()
        .split(',')
        .map(|id| id.parse().ok().filter(|id| *id > 0).map(FilmId))
        .collect::<Option<Vec<_>>>()
        .ok_or_else(|| AppError::Validation("films must be film ids, like 27205,157336".into()))?;
    let watched = service.watched_among(actor.id, &films).await?;
    Ok(Json(WatchedFilmsDto {
        films: watched.into_iter().map(|film| film.0).collect(),
    }))
}

// ---------------------------------------------------------------------------------------------
// Visiting a cinema
// ---------------------------------------------------------------------------------------------

/// A film in a profile list: enough for a poster card.
#[derive(Debug, Serialize, ToSchema)]
pub struct ProfileFilmCard {
    id: i64,
    title: String,
    release_year: Option<i32>,
    /// TMDB image path (`/abc.jpg`); clients build the image URL.
    poster_path: Option<String>,
    /// `YYYY-MM-DD`: the Turkish release date when known, else the primary release date; `null`
    /// when the catalogue has none.
    #[schema(format = Date)]
    release_date: Option<String>,
    /// `release_date` is the Turkish date; `false` when it is the worldwide date or absent.
    turkish_date: bool,
    /// Directors in credit order; empty when the film's details are not stored.
    directors: Vec<ProfilePersonDto>,
}

/// A person of a film.
#[derive(Debug, Serialize, ToSchema)]
pub struct ProfilePersonDto {
    /// Catalog's person id (`GET /api/people/{id}`).
    id: i64,
    name: String,
}

impl From<FilmCard> for ProfileFilmCard {
    fn from(card: FilmCard) -> Self {
        Self {
            id: card.id.0,
            title: card.title,
            release_year: card.release_year,
            poster_path: card.poster_path,
            release_date: card.release_date,
            turkish_date: card.turkish_date,
            directors: card
                .directors
                .into_iter()
                .map(|director| ProfilePersonDto {
                    id: director.id.0,
                    name: director.name,
                })
                .collect(),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct LobbyDto {
    /// The owner's user id: block (`PUT /api/users/me/blocks/{user_id}`) and report (target
    /// `user`) address them by it (FR-02.6, FR-02.8).
    id: Uuid,
    username: String,
    /// `null` until the owner sets one: show the username alone.
    display_name: Option<String>,
    /// `null`: no bio. May hold line breaks.
    bio: Option<String>,
    /// At most four, in the owner's order.
    favorites: Vec<ProfileFilmCard>,
    /// `null`: no photo, show the default image. Otherwise the photo is at
    /// `GET /api/profiles/{username}/photo?v={photo_version}`; the value changes with every new
    /// photo, so the URL can be cached.
    photo_version: Option<String>,
    /// A verified account (FR-03.4): show the blue tick after the @username.
    verified: bool,
    /// The blue tick's account type; `null` unless `verified`.
    account_type: Option<identity::AccountType>,
    sections: LobbySectionsDto,
    /// Different films in the diary; `null` when `sections.diary` is false.
    film_count: Option<u32>,
    /// Reviews not removed by moderation; `null` when `sections.reviews` is false.
    review_count: Option<u32>,
    /// Lists not removed by moderation; `null` when `sections.lists` is false.
    list_count: Option<u32>,
}

/// Which sections of this cinema the caller may open (FR-02.3, FR-07.8). A `false` section is
/// left out of the page with no lock or placeholder (SC-02.1).
#[derive(Debug, Serialize, ToSchema)]
pub struct LobbySectionsDto {
    /// The diary, the Watched shelf and individual ratings.
    diary: bool,
    reviews: bool,
    lists: bool,
    watchlist: bool,
    stats: bool,
}

impl From<LobbySections> for LobbySectionsDto {
    fn from(sections: LobbySections) -> Self {
        Self {
            diary: sections.diary,
            reviews: sections.reviews,
            lists: sections.lists,
            watchlist: sections.watchlist,
            stats: sections.stats,
        }
    }
}

impl From<Lobby> for LobbyDto {
    fn from(lobby: Lobby) -> Self {
        Self {
            id: lobby.user.0,
            username: lobby.username,
            display_name: lobby.display_name,
            bio: lobby.bio,
            favorites: lobby.favorites.into_iter().map(Into::into).collect(),
            photo_version: lobby.photo_version,
            verified: lobby.verified,
            account_type: lobby.account_type,
            sections: lobby.sections.into(),
            film_count: lobby.film_count,
            review_count: lobby.review_count,
            list_count: lobby.list_count,
        }
    }
}

/// The lobby of a cinema (FR-07.1, FR-07.8). Login is optional.
#[utoipa::path(
    get,
    path = "/api/profiles/{username}",
    tag = "profile",
    params(("username" = String, Path, description = "Any case")),
    responses(
        (status = 200, description = "The lobby", body = LobbyDto),
        (status = 401, description = "`unauthorized`: an invalid token (no token is fine)"),
        (status = 404, description = "`not_found`: no such user, or the profile is hidden"),
    )
)]
pub(crate) async fn lobby(
    State(service): State<ProfileService>,
    actor: Option<Actor>,
    Path(username): Path<String>,
) -> Result<Json<LobbyDto>, AppError> {
    Ok(Json(service.lobby(actor.as_ref(), &username).await?.into()))
}

/// A photo file in the contract: the raw bytes of a JPEG, PNG or WebP image.
pub struct PhotoFile;

impl utoipa::PartialSchema for PhotoFile {
    fn schema() -> utoipa::openapi::RefOr<utoipa::openapi::schema::Schema> {
        use utoipa::openapi::schema::{KnownFormat, ObjectBuilder, SchemaFormat, Type};
        ObjectBuilder::new()
            .schema_type(Type::String)
            .format(Some(SchemaFormat::KnownFormat(KnownFormat::Binary)))
            .into()
    }
}

impl ToSchema for PhotoFile {}

#[derive(Debug, Serialize, ToSchema)]
pub struct PhotoSaved {
    /// The lobby's new `photo_version`.
    photo_version: String,
}

/// Sets the caller's profile photo (FR-07.4), replacing an older one. The body is the image
/// itself, at most 5 MB; its type is judged by its bytes, not by `Content-Type`. Metadata
/// (EXIF, GPS position, comments) is removed before it is stored.
#[utoipa::path(
    put,
    path = "/api/profiles/me/photo",
    tag = "profile",
    security(("bearer" = [])),
    request_body(content = PhotoFile, content_type = "application/octet-stream"),
    responses(
        (status = 200, description = "Saved", body = PhotoSaved),
        (status = 401, description = "`unauthorized`"),
        (status = 422, description = "`validation`: over 5 MB, not a JPEG, PNG or WebP, animated, or more than 4096 pixels on a side"),
        (status = 429, description = "`rate_limited`: too many writes, more than 10 photos in an hour, or too many uploads on the server at once (retry after a second)"),
    )
)]
pub(crate) async fn set_photo(
    State(service): State<ProfileService>,
    actor: Actor,
    headers: HeaderMap,
    // Taken unread (SR-13): the write limit, the photo limit and the upload places are checked
    // before a byte is buffered, so they bound memory, not only stored photos.
    body: Body,
) -> Result<Json<PhotoSaved>, AppError> {
    service.check_write_limit(actor.id)?;
    let declared = headers
        .get(header::CONTENT_LENGTH)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<u64>().ok());
    if declared.is_some_and(|length| length > PHOTO_MAX_BYTES as u64) {
        return Err(too_large());
    }
    let started = service.start_photo_upload(actor.id)?;
    let body = match Limited::new(body, PHOTO_MAX_BYTES).collect().await {
        Ok(collected) => collected.to_bytes(),
        Err(error) if error.is::<LengthLimitError>() => return Err(too_large()),
        Err(_) => {
            return Err(AppError::Validation(
                "Couldn't read the photo. Try again.".to_owned(),
            ));
        }
    };
    let photo_version = service.save_photo(started, &body).await?;
    Ok(Json(PhotoSaved { photo_version }))
}

/// Removes the caller's profile photo; the lobby shows the default image. Harmless without one.
#[utoipa::path(
    delete,
    path = "/api/profiles/me/photo",
    tag = "profile",
    security(("bearer" = [])),
    responses(
        (status = 204, description = "Removed"),
        (status = 401, description = "`unauthorized`"),
        (status = 429, description = "`rate_limited`"),
    )
)]
pub(crate) async fn remove_photo(
    State(service): State<ProfileService>,
    actor: Actor,
) -> Result<StatusCode, AppError> {
    service.check_write_limit(actor.id)?;
    service.remove_photo(actor.id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// The profile photo of a cinema, with the lobby's privacy rule. Login is optional; apps send
/// their token (fetch the image with the API client, not a bare `<img src>`), so a match sees a
/// matches-only profile's photo.
#[utoipa::path(
    get,
    path = "/api/profiles/{username}/photo",
    tag = "profile",
    params(
        ("username" = String, Path, description = "Any case"),
        ("v" = Option<String>, Query, description = "The lobby's `photo_version`; only makes the URL change with the photo"),
    ),
    responses(
        (status = 200, description = "The image; `Cache-Control: private, no-cache` with the version as `ETag`", content(
            (PhotoFile = "image/jpeg"),
            (PhotoFile = "image/png"),
            (PhotoFile = "image/webp"),
        )),
        (status = 304, description = "`If-None-Match` names the current version; sent only after the privacy check"),
        (status = 401, description = "`unauthorized`: an invalid token (no token is fine)"),
        (status = 404, description = "`not_found`: no such user, the profile is hidden, or no photo"),
    )
)]
pub(crate) async fn photo(
    State(service): State<ProfileService>,
    actor: Option<Actor>,
    Path(username): Path<String>,
    request: HeaderMap,
) -> Result<impl IntoResponse, AppError> {
    // The privacy check runs first, so a `304` is never an answer to a hidden viewer.
    let photo = service.visible_photo(actor.as_ref(), &username).await?;
    let etag = format!("\"{}\"", photo.version);
    let headers = [
        (header::ETAG, etag.clone()),
        // Kept only in the viewer's own browser and checked again on every view, so a block,
        // a privacy change or a suspension takes effect at once (SEC-PROF-06). The apps put the
        // version in the URL; an unchanged photo costs a `304`.
        (header::CACHE_CONTROL, "private, no-cache".to_owned()),
    ];
    if not_modified(&request, &etag) {
        return Ok((StatusCode::NOT_MODIFIED, headers).into_response());
    }
    Ok((
        headers,
        [
            (header::CONTENT_TYPE, photo.content_type),
            // An image only: never sniffed as another type, never run as a page.
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff".to_owned()),
            (
                header::CONTENT_SECURITY_POLICY,
                "default-src 'none'; sandbox".to_owned(),
            ),
        ],
        photo.bytes,
    )
        .into_response())
}

/// Whether the request's `If-None-Match` names `etag` (or is `*`).
fn not_modified(request: &HeaderMap, etag: &str) -> bool {
    request
        .get_all(header::IF_NONE_MATCH)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(','))
        .map(|tag| tag.trim().trim_start_matches("W/"))
        .any(|tag| tag == etag || tag == "*")
}

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct DiaryQuery {
    /// Only viewings of this year.
    year: Option<i32>,
    /// 1–12, only together with `year`.
    month: Option<u32>,
    /// 1–100, default 1; 30 entries per page.
    page: Option<u32>,
}

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct PageQuery {
    /// 1–100, default 1; 30 items per page.
    page: Option<u32>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct DiaryEntryDto {
    id: Uuid,
    film: ProfileFilmCard,
    #[schema(format = Date)]
    watched_on: String,
    /// The rating given in this log, in stars.
    rating: Option<f32>,
    rewatch: bool,
    /// Missing when there is none, a moderator removed it, or the owner's reviews are hidden.
    review: Option<ReviewDto>,
}

/// A review (FR-08.3). With `spoiler`, show the text only after the reader chooses to.
#[derive(Debug, Serialize, ToSchema)]
pub struct ReviewDto {
    id: Uuid,
    text: String,
    spoiler: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct DiaryPageDto {
    /// Newest viewing first.
    entries: Vec<DiaryEntryDto>,
    page: u32,
    has_more: bool,
    /// Items matching the request's filters, over all pages.
    total: u32,
}

impl From<DiaryItem> for DiaryEntryDto {
    fn from(item: DiaryItem) -> Self {
        Self {
            id: item.entry.id,
            film: item.film.into(),
            watched_on: item.entry.watched_on,
            rating: item.entry.rating,
            rewatch: item.entry.rewatch,
            review: item.entry.review.map(|review| ReviewDto {
                id: review.id,
                text: review.text,
                spoiler: review.spoiler,
            }),
        }
    }
}

impl From<Page<DiaryItem>> for DiaryPageDto {
    fn from(page: Page<DiaryItem>) -> Self {
        Self {
            entries: page.items.into_iter().map(Into::into).collect(),
            page: page.page,
            has_more: page.has_more,
            total: page.total,
        }
    }
}

/// The diary of a cinema (FR-08.5), newest viewing first. Login is optional.
#[utoipa::path(
    get,
    path = "/api/profiles/{username}/diary",
    tag = "profile",
    params(("username" = String, Path, description = "Any case"), DiaryQuery),
    responses(
        (status = 200, description = "One page of the diary", body = DiaryPageDto),
        (status = 401, description = "`unauthorized`: an invalid token (no token is fine)"),
        (status = 404, description = "`not_found`: no such user, or the diary is hidden"),
        (status = 422, description = "`validation`: bad year, month or page"),
    )
)]
pub(crate) async fn diary(
    State(service): State<ProfileService>,
    actor: Option<Actor>,
    Path(username): Path<String>,
    query: Result<Query<DiaryQuery>, QueryRejection>,
) -> Result<Json<DiaryPageDto>, AppError> {
    let Query(query) = query.map_err(bad_query)?;
    let page = service
        .visible_diary(
            actor.as_ref(),
            &username,
            query.year,
            query.month,
            query.page.unwrap_or(1),
        )
        .await?;
    Ok(Json(page.into()))
}

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct DiaryMonthsQuery {
    /// Required, 1–9999.
    year: Option<i32>,
}

/// Viewings per month of one year of a diary.
#[derive(Debug, Serialize, ToSchema)]
pub struct DiaryMonthsDto {
    year: i32,
    /// Twelve months, January first.
    months: Vec<MonthCountDto>,
}

/// The diary's viewings per month of a year, for the month filter (W-DIARY-03, M-DIARY-04;
/// BG-PROF-13). It follows the diary's privacy level, not the statistics'. Login is optional.
#[utoipa::path(
    get,
    path = "/api/profiles/{username}/diary/months",
    tag = "profile",
    params(("username" = String, Path, description = "Any case"), DiaryMonthsQuery),
    responses(
        (status = 200, description = "Twelve months of the year", body = DiaryMonthsDto),
        (status = 401, description = "`unauthorized`: an invalid token (no token is fine)"),
        (status = 404, description = "`not_found`: no such user, or the diary is hidden"),
        (status = 422, description = "`validation`: no year, or a year outside 1–9999"),
    )
)]
pub(crate) async fn diary_months(
    State(service): State<ProfileService>,
    actor: Option<Actor>,
    Path(username): Path<String>,
    query: Result<Query<DiaryMonthsQuery>, QueryRejection>,
) -> Result<Json<DiaryMonthsDto>, AppError> {
    let Query(query) = query.map_err(bad_query)?;
    let year = query
        .year
        .ok_or_else(|| AppError::Validation("Choose a year.".to_owned()))?;
    let months = service
        .visible_diary_months(actor.as_ref(), &username, year)
        .await?;
    Ok(Json(DiaryMonthsDto {
        year,
        months: (1..)
            .zip(months)
            .map(|(month, viewings)| MonthCountDto { month, viewings })
            .collect(),
    }))
}

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ShelvesQuery {
    /// `watched` (default, latest watch first), `rating` (highest first, unrated last) or
    /// `release` (newest first, unknown last).
    sort: Option<String>,
    /// Only films watched in this year.
    year: Option<i32>,
    /// 1–100, default 1; 30 films per page.
    page: Option<u32>,
}

/// A film on the shelves: watched at least once.
#[derive(Debug, Serialize, ToSchema)]
pub struct ShelfFilmDto {
    film: ProfileFilmCard,
    /// The latest watch date in the chosen year, or ever.
    #[schema(format = Date)]
    last_watched: String,
    /// The owner's current rating in stars.
    rating: Option<f32>,
}

impl From<ShelfFilm> for ShelfFilmDto {
    fn from(item: ShelfFilm) -> Self {
        Self {
            film: item.film.into(),
            last_watched: item.last_watched,
            rating: item.rating,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ShelvesPageDto {
    films: Vec<ShelfFilmDto>,
    page: u32,
    has_more: bool,
    /// Items matching the request's filters, over all pages.
    total: u32,
}

/// The shelves of a cinema (FR-07.6): each watched film once. They show the diary, so they
/// follow the diary's privacy. Login is optional.
#[utoipa::path(
    get,
    path = "/api/profiles/{username}/shelves",
    tag = "profile",
    params(("username" = String, Path, description = "Any case"), ShelvesQuery),
    responses(
        (status = 200, description = "One page of the shelves", body = ShelvesPageDto),
        (status = 401, description = "`unauthorized`: an invalid token (no token is fine)"),
        (status = 404, description = "`not_found`: no such user, or the diary is hidden"),
        (status = 422, description = "`validation`: bad sort, year or page"),
    )
)]
pub(crate) async fn shelves(
    State(service): State<ProfileService>,
    actor: Option<Actor>,
    Path(username): Path<String>,
    query: Result<Query<ShelvesQuery>, QueryRejection>,
) -> Result<Json<ShelvesPageDto>, AppError> {
    let Query(query) = query.map_err(bad_query)?;
    let sort = ShelfSort::parse(query.sort.as_deref())?;
    let page = service
        .visible_shelves(
            actor.as_ref(),
            &username,
            sort,
            query.year,
            query.page.unwrap_or(1),
        )
        .await?;
    Ok(Json(ShelvesPageDto {
        films: page.items.into_iter().map(Into::into).collect(),
        page: page.page,
        has_more: page.has_more,
        total: page.total,
    }))
}

#[derive(Debug, Serialize, ToSchema)]
pub struct WatchlistPageDto {
    /// In the requested order (most recently added first by default).
    films: Vec<ProfileFilmCard>,
    page: u32,
    has_more: bool,
    /// Items matching the request's filters, over all pages (with `sort=release` or
    /// `unreleased=true`, of the 3000 most recently added films at most).
    total: u32,
}

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct WatchlistQuery {
    /// `added` (default, most recently added first) or `release` (soonest release first, films
    /// without a date last).
    sort: Option<String>,
    /// `true`: only films whose release date (Turkish, else worldwide) is after today in
    /// Istanbul. Default `false`.
    unreleased: Option<bool>,
    /// 1–100, default 1; 30 films per page.
    page: Option<u32>,
}

/// The watchlist of a cinema (FR-07.5, FR-08.6). Login is optional.
#[utoipa::path(
    get,
    path = "/api/profiles/{username}/watchlist",
    tag = "profile",
    params(("username" = String, Path, description = "Any case"), WatchlistQuery),
    responses(
        (status = 200, description = "One page of the watchlist", body = WatchlistPageDto),
        (status = 401, description = "`unauthorized`: an invalid token (no token is fine)"),
        (status = 404, description = "`not_found`: no such user, or the watchlist is hidden"),
        (status = 422, description = "`validation`: bad sort or page"),
    )
)]
pub(crate) async fn watchlist(
    State(service): State<ProfileService>,
    actor: Option<Actor>,
    Path(username): Path<String>,
    query: Result<Query<WatchlistQuery>, QueryRejection>,
) -> Result<Json<WatchlistPageDto>, AppError> {
    let Query(query) = query.map_err(|_| {
        AppError::Validation(
            "Use `added` or `release` for `sort`, `true` or `false` for `unreleased` and a whole number (1–100) for `page`."
                .to_owned(),
        )
    })?;
    let sort = WatchlistSort::parse(query.sort.as_deref())?;
    let unreleased = query.unreleased.unwrap_or(false);
    let page = service
        .visible_watchlist(
            actor.as_ref(),
            &username,
            sort,
            unreleased,
            query.page.unwrap_or(1),
        )
        .await?;
    Ok(Json(WatchlistPageDto {
        films: page.items.into_iter().map(Into::into).collect(),
        page: page.page,
        has_more: page.has_more,
        total: page.total,
    }))
}

// ---------------------------------------------------------------------------------------------
// Yearly statistics (FR-08.8)
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct StatsQuery {
    /// The year, 1–9999 (required). A year without viewings answers zeros.
    year: Option<i32>,
}

/// Viewings in one month.
#[derive(Debug, Serialize, ToSchema)]
pub struct MonthCountDto {
    /// 1–12.
    month: u32,
    viewings: u32,
}

/// Films of the year with one current rating.
#[derive(Debug, Serialize, ToSchema)]
pub struct RatingCountDto {
    /// 0.5–5.
    stars: f32,
    films: u32,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct GenreCountDto {
    name: String,
    films: u32,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct DirectorCountDto {
    /// Catalog's person id (`GET /api/people/{id}`).
    id: i64,
    name: String,
    films: u32,
}

/// The statistics of one year (FR-08.8). Every figure follows the watch date.
#[derive(Debug, Serialize, ToSchema)]
pub struct YearStatsDto {
    year: i32,
    /// Different films watched; a rewatch does not add a film.
    films: u32,
    /// Diary entries, rewatches included.
    viewings: u32,
    /// Runtime of every viewing in minutes (divide by 60 for hours).
    minutes_watched: i64,
    /// Viewings of films without a known runtime: when not 0, `minutes_watched` is a lower bound.
    viewings_without_runtime: u32,
    /// Twelve months, January first, each with its viewings.
    per_month: Vec<MonthCountDto>,
    /// Ten half-star steps from 0.5 to 5, each with the films of the year that have that
    /// current rating.
    ratings: Vec<RatingCountDto>,
    /// Films of the year without a current rating.
    unrated_films: u32,
    /// At most 10, most films first.
    genres: Vec<GenreCountDto>,
    /// At most 10, most films first.
    directors: Vec<DirectorCountDto>,
    /// The year's best-rated films by current rating, at most 6; `null` when the caller may see
    /// the statistics but not the diary (individual ratings are diary data).
    top_rated: Option<Vec<TopRatedFilmDto>>,
}

/// One of the year's best-rated films.
#[derive(Debug, Serialize, ToSchema)]
pub struct TopRatedFilmDto {
    film: ProfileFilmCard,
    /// Current rating in stars.
    rating: f32,
}

impl From<TopRatedFilm> for TopRatedFilmDto {
    fn from(top: TopRatedFilm) -> Self {
        Self {
            film: top.film.into(),
            rating: top.rating,
        }
    }
}

impl YearStatsDto {
    fn new(stats: YearStats, top_rated: Option<Vec<TopRatedFilm>>) -> Self {
        Self {
            top_rated: top_rated.map(|films| films.into_iter().map(Into::into).collect()),
            ..stats.into()
        }
    }
}

impl From<YearStats> for YearStatsDto {
    fn from(stats: YearStats) -> Self {
        Self {
            top_rated: None,
            year: stats.year,
            films: stats.films,
            viewings: stats.viewings,
            minutes_watched: stats.minutes,
            viewings_without_runtime: stats.viewings_without_runtime,
            per_month: (1..)
                .zip(stats.per_month)
                .map(|(month, viewings)| MonthCountDto { month, viewings })
                .collect(),
            ratings: (1i16..)
                .zip(stats.ratings)
                .map(|(half_stars, films)| RatingCountDto {
                    stars: crate::domain::stars_from_half(half_stars),
                    films,
                })
                .collect(),
            unrated_films: stats.unrated_films,
            genres: stats
                .genres
                .into_iter()
                .map(|genre| GenreCountDto {
                    name: genre.name,
                    films: genre.films,
                })
                .collect(),
            directors: stats
                .directors
                .into_iter()
                .map(|director| DirectorCountDto {
                    id: director.id.0,
                    name: director.name,
                    films: director.films,
                })
                .collect(),
        }
    }
}

/// The yearly statistics of a cinema (FR-08.8). They have their own privacy level (FR-02.3), so
/// the owner can share the page (SC-08.1). Login is optional.
#[utoipa::path(
    get,
    path = "/api/profiles/{username}/stats",
    tag = "profile",
    params(("username" = String, Path, description = "Any case"), StatsQuery),
    responses(
        (status = 200, description = "The statistics of the year", body = YearStatsDto),
        (status = 401, description = "`unauthorized`: an invalid token (no token is fine)"),
        (status = 404, description = "`not_found`: no such user, or the statistics are hidden"),
        (status = 422, description = "`validation`: no year, or a year outside 1–9999"),
    )
)]
pub(crate) async fn stats(
    State(service): State<ProfileService>,
    actor: Option<Actor>,
    Path(username): Path<String>,
    query: Result<Query<StatsQuery>, QueryRejection>,
) -> Result<Json<YearStatsDto>, AppError> {
    let Query(query) = query.map_err(bad_query)?;
    let year = query
        .year
        .ok_or_else(|| AppError::Validation("Choose a year for the statistics.".to_owned()))?;
    let stats = service
        .visible_stats(actor.as_ref(), &username, year)
        .await?;
    let top_rated = service
        .visible_top_rated(actor.as_ref(), &username, year)
        .await?;
    Ok(Json(YearStatsDto::new(stats, top_rated)))
}

// ---------------------------------------------------------------------------------------------
// The film page (FR-08.7)
// ---------------------------------------------------------------------------------------------

/// A review on the film page. With `spoiler`, show the text only after the reader chooses to.
#[derive(Debug, Serialize, ToSchema)]
pub struct FilmReviewDto {
    id: Uuid,
    /// The author's user id: block (`PUT /api/users/me/blocks/{user_id}`) and report address
    /// them by it.
    author_id: Uuid,
    /// The author; their cinema is `GET /api/profiles/{username}`.
    username: String,
    /// The author's display name; `null` when unset or their profile is hidden from the caller.
    display_name: Option<String>,
    /// The author's photo: load `GET /api/profiles/{username}/photo?v={photo_version}`; `null`
    /// without a photo or when their profile is hidden from the caller.
    photo_version: Option<String>,
    /// The author is verified (blue tick).
    verified: bool,
    text: String,
    spoiler: bool,
    /// The viewing the review belongs to; `null` when the caller may not see the author's
    /// diary (the date is diary data). The author always gets it.
    #[schema(format = Date)]
    watched_on: Option<String>,
    /// The rating given in that log, in stars; `null` when not rated, or when the caller may
    /// not see the author's diary.
    rating: Option<f32>,
    /// Whether that log is a rewatch; `null` when the caller may not see the author's diary.
    rewatch: Option<bool>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct FilmReviewsDto {
    /// Ten half-star steps from 0.5 to 5, each with the ratings in the average.
    rating_distribution: Vec<RatingBucketDto>,
    /// Average of the current ratings, in stars with two decimals; `null` without ratings.
    /// Every rating counts, whatever the rater's privacy levels, also a single one, except the
    /// ratings of suspended users.
    average_rating: Option<f32>,
    /// The ratings in the average.
    rating_count: i64,
    /// Newest first; only reviews the caller may see.
    reviews: Vec<FilmReviewDto>,
    page: u32,
    has_more: bool,
}

/// The ratings of one half-star step.
#[derive(Debug, Serialize, ToSchema)]
pub struct RatingBucketDto {
    /// 0.5–5.
    stars: f32,
    ratings: i64,
}

impl From<FilmReviews> for FilmReviewsDto {
    fn from(film: FilmReviews) -> Self {
        Self {
            rating_distribution: (1i16..)
                .zip(film.rating_distribution)
                .map(|(half_stars, ratings)| RatingBucketDto {
                    stars: crate::domain::stars_from_half(half_stars),
                    ratings,
                })
                .collect(),
            average_rating: film.average_rating,
            rating_count: film.rating_count,
            reviews: film
                .reviews
                .items
                .into_iter()
                .map(|review| FilmReviewDto {
                    id: review.id,
                    author_id: review.author.0,
                    username: review.username,
                    display_name: review.display_name,
                    photo_version: review.photo_version,
                    verified: review.verified,
                    text: review.text,
                    spoiler: review.spoiler,
                    watched_on: review.watched_on,
                    rating: review.rating,
                    rewatch: review.rewatch,
                })
                .collect(),
            page: film.reviews.page,
            has_more: film.reviews.has_more,
        }
    }
}

/// The film page's Solaris rating and reviews (FR-08.7), newest first. Reviews of hidden,
/// blocked or suspended authors and removed reviews are left out. Login is optional.
#[utoipa::path(
    get,
    path = "/api/films/{film_id}/reviews",
    tag = "profile",
    params(("film_id" = i64, Path, description = "TMDB film id"), PageQuery),
    responses(
        (status = 200, description = "The average and one page of reviews", body = FilmReviewsDto),
        (status = 401, description = "`unauthorized`: an invalid token (no token is fine)"),
        (status = 404, description = "`not_found`: the film is not in the catalogue"),
        (status = 422, description = "`validation`: bad page"),
    )
)]
pub(crate) async fn film_reviews(
    State(service): State<ProfileService>,
    actor: Option<Actor>,
    path: FilmPath,
    query: Result<Query<PageQuery>, QueryRejection>,
) -> Result<Json<FilmReviewsDto>, AppError> {
    let film = film(path)?;
    let Query(query) = query.map_err(bad_query)?;
    let reviews = service
        .film_reviews(actor.as_ref(), film, query.page.unwrap_or(1))
        .await?;
    Ok(Json(reviews.into()))
}

// ---------------------------------------------------------------------------------------------
// Custom lists (FR-07.7)
// ---------------------------------------------------------------------------------------------

type ListPath = Result<Path<Uuid>, PathRejection>;
type ListFilmPath = Result<Path<(Uuid, i64)>, PathRejection>;

fn list_id(path: ListPath) -> Result<Uuid, AppError> {
    let Path(id) = path.map_err(|_| AppError::NotFound)?;
    Ok(id)
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ListRequest {
    /// 1–100 characters; passes the content filter with the description.
    title: String,
    /// At most 1000 characters; empty or missing means none.
    description: Option<String>,
}

impl From<ListRequest> for ListTexts {
    fn from(request: ListRequest) -> Self {
        Self {
            title: request.title,
            description: request.description,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CreatedList {
    id: Uuid,
}

/// Creates a custom list (FR-07.7); at most 100 per user.
#[utoipa::path(
    post,
    path = "/api/lists",
    tag = "profile",
    security(("bearer" = [])),
    request_body = ListRequest,
    responses(
        (status = 201, description = "Created", body = CreatedList),
        (status = 401, description = "`unauthorized`"),
        (status = 422, description = "`validation`: bad or blocked texts, or 100 lists already"),
        (status = 429, description = "`rate_limited`"),
    )
)]
pub(crate) async fn create_list(
    State(service): State<ProfileService>,
    actor: Actor,
    JsonBody(body): JsonBody<ListRequest>,
) -> Result<(StatusCode, Json<CreatedList>), AppError> {
    service.check_write_limit(actor.id)?;
    let id = service.create_list(actor.id, body.into()).await?;
    Ok((StatusCode::CREATED, Json(CreatedList { id })))
}

/// Changes the title and description of one of the caller's lists.
#[utoipa::path(
    put,
    path = "/api/lists/{list_id}",
    tag = "profile",
    security(("bearer" = [])),
    params(("list_id" = Uuid, Path, description = "List id")),
    request_body = ListRequest,
    responses(
        (status = 204, description = "Changed"),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`: not the caller's list"),
        (status = 409, description = "`conflict`: a moderator removed the list"),
        (status = 422, description = "`validation`: bad or blocked texts"),
        (status = 429, description = "`rate_limited`"),
    )
)]
pub(crate) async fn change_list(
    State(service): State<ProfileService>,
    actor: Actor,
    list_path: ListPath,
    JsonBody(body): JsonBody<ListRequest>,
) -> Result<StatusCode, AppError> {
    service.check_write_limit(actor.id)?;
    service
        .change_list(actor.id, list_id(list_path)?, body.into())
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Deletes one of the caller's lists with its films.
#[utoipa::path(
    delete,
    path = "/api/lists/{list_id}",
    tag = "profile",
    security(("bearer" = [])),
    params(("list_id" = Uuid, Path, description = "List id")),
    responses(
        (status = 204, description = "Deleted"),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`: not the caller's list"),
        (status = 429, description = "`rate_limited`"),
    )
)]
pub(crate) async fn delete_list(
    State(service): State<ProfileService>,
    actor: Actor,
    list_path: ListPath,
) -> Result<StatusCode, AppError> {
    service.check_write_limit(actor.id)?;
    service.delete_list(actor.id, list_id(list_path)?).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AddFilmRequest {
    film_id: i64,
}

/// Adds a film at the end of one of the caller's lists; a film already on it is refused.
#[utoipa::path(
    post,
    path = "/api/lists/{list_id}/films",
    tag = "profile",
    security(("bearer" = [])),
    params(("list_id" = Uuid, Path, description = "List id")),
    request_body = AddFilmRequest,
    responses(
        (status = 204, description = "Added"),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`: not the caller's list, or not a film"),
        (status = 409, description = "`conflict`: already on the list, or the list was removed"),
        (status = 422, description = "`validation`: the list holds 500 films"),
        (status = 429, description = "`rate_limited`"),
    )
)]
pub(crate) async fn add_to_list(
    State(service): State<ProfileService>,
    actor: Actor,
    list_path: ListPath,
    JsonBody(body): JsonBody<AddFilmRequest>,
) -> Result<StatusCode, AppError> {
    service.check_write_limit(actor.id)?;
    service
        .add_to_list(actor.id, list_id(list_path)?, FilmId(body.film_id))
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Takes a film off one of the caller's lists; one that is not on it is fine.
#[utoipa::path(
    delete,
    path = "/api/lists/{list_id}/films/{film_id}",
    tag = "profile",
    security(("bearer" = [])),
    params(
        ("list_id" = Uuid, Path, description = "List id"),
        ("film_id" = i64, Path, description = "TMDB movie id"),
    ),
    responses(
        (status = 204, description = "Not on the list now"),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`: not the caller's list"),
        (status = 409, description = "`conflict`: the list was removed"),
        (status = 429, description = "`rate_limited`"),
    )
)]
pub(crate) async fn remove_from_list(
    State(service): State<ProfileService>,
    actor: Actor,
    path: ListFilmPath,
) -> Result<StatusCode, AppError> {
    service.check_write_limit(actor.id)?;
    let Path((list, film)) = path.map_err(|_| AppError::NotFound)?;
    service
        .remove_from_list(actor.id, list, FilmId(film))
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ListFilmsRequest {
    /// The whole list in its new order: at most 500 films, none twice.
    films: Vec<i64>,
}

/// Replaces the films of one of the caller's lists in one call: adds, removes and orders at once
/// (W-LISTS-04, M-LISTS-03; BG-PROF-11). An empty list clears it.
#[utoipa::path(
    put,
    path = "/api/lists/{list_id}/films",
    tag = "profile",
    security(("bearer" = [])),
    params(("list_id" = Uuid, Path, description = "List id")),
    request_body = ListFilmsRequest,
    responses(
        (status = 204, description = "Saved"),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`: not the caller's list, or a film not in the catalogue"),
        (status = 409, description = "`conflict`: the list was removed"),
        (status = 422, description = "`validation`: more than 500 films, or a film twice"),
        (status = 429, description = "`rate_limited`"),
    )
)]
pub(crate) async fn replace_list_films(
    State(service): State<ProfileService>,
    actor: Actor,
    list_path: ListPath,
    JsonBody(body): JsonBody<ListFilmsRequest>,
) -> Result<StatusCode, AppError> {
    service.check_write_limit(actor.id)?;
    let films: Vec<FilmId> = body.films.into_iter().map(FilmId).collect();
    service
        .replace_list_films(actor.id, list_id(list_path)?, &films)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ListPositionRequest {
    /// 1 = first; at most the number of films on the list.
    position: u32,
}

/// Moves one film of one of the caller's lists to a new position (M-LISTS-03, W-LISTS-04;
/// BG-PROF-12). Moving to the same place changes nothing.
#[utoipa::path(
    put,
    path = "/api/lists/{list_id}/films/{film_id}/position",
    tag = "profile",
    security(("bearer" = [])),
    params(
        ("list_id" = Uuid, Path, description = "List id"),
        ("film_id" = i64, Path, description = "TMDB movie id"),
    ),
    request_body = ListPositionRequest,
    responses(
        (status = 204, description = "Moved"),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`: not the caller's list, or the film is not on it"),
        (status = 409, description = "`conflict`: the list was removed"),
        (status = 422, description = "`validation`: position 0 or beyond the end"),
        (status = 429, description = "`rate_limited`"),
    )
)]
pub(crate) async fn move_list_film(
    State(service): State<ProfileService>,
    actor: Actor,
    path: ListFilmPath,
    JsonBody(body): JsonBody<ListPositionRequest>,
) -> Result<StatusCode, AppError> {
    service.check_write_limit(actor.id)?;
    let Path((list, film)) = path.map_err(|_| AppError::NotFound)?;
    service
        .move_list_film(actor.id, list, FilmId(film), body.position)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ListOrderRequest {
    /// Every film of the list exactly once, in the new order.
    films: Vec<i64>,
}

/// Puts the films of one of the caller's lists in a new order.
#[utoipa::path(
    put,
    path = "/api/lists/{list_id}/order",
    tag = "profile",
    security(("bearer" = [])),
    params(("list_id" = Uuid, Path, description = "List id")),
    request_body = ListOrderRequest,
    responses(
        (status = 204, description = "Reordered"),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`: not the caller's list"),
        (status = 409, description = "`conflict`: the list was removed"),
        (status = 422, description = "`validation`: not exactly the list's films"),
        (status = 429, description = "`rate_limited`"),
    )
)]
pub(crate) async fn reorder_list(
    State(service): State<ProfileService>,
    actor: Actor,
    list_path: ListPath,
    JsonBody(body): JsonBody<ListOrderRequest>,
) -> Result<StatusCode, AppError> {
    service.check_write_limit(actor.id)?;
    let films: Vec<FilmId> = body.films.into_iter().map(FilmId).collect();
    service
        .reorder_list(actor.id, list_id(list_path)?, &films)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ListDto {
    id: Uuid,
    /// The owner's username (the same as `owner.username`).
    username: String,
    owner: ListOwnerDto,
    title: String,
    description: Option<String>,
    /// Last change of the texts or the films (RFC 3339).
    #[serde(with = "time::serde::rfc3339")]
    #[schema(value_type = String, format = DateTime)]
    updated_at: OffsetDateTime,
    /// One page of the films, in the owner's order.
    films: Vec<ProfileFilmCard>,
    page: u32,
    has_more: bool,
}

/// The owner of a list, as their lobby shows them to the caller.
#[derive(Debug, Serialize, ToSchema)]
pub struct ListOwnerDto {
    id: Uuid,
    username: String,
    display_name: Option<String>,
    /// As the lobby's: the photo is at `GET /api/profiles/{username}/photo?v=…`.
    photo_version: Option<String>,
    verified: bool,
}

impl From<ListView> for ListDto {
    fn from(view: ListView) -> Self {
        Self {
            id: view.id,
            owner: ListOwnerDto {
                id: view.owner.0,
                username: view.username.clone(),
                display_name: view.owner_display_name,
                photo_version: view.owner_photo_version,
                verified: view.owner_verified,
            },
            username: view.username,
            title: view.title,
            description: view.description,
            updated_at: view.updated_at,
            films: view.films.items.into_iter().map(Into::into).collect(),
            page: view.films.page,
            has_more: view.films.has_more,
        }
    }
}

/// A list with one page of its films (FR-07.7, FR-07.8). Login is optional.
#[utoipa::path(
    get,
    path = "/api/lists/{list_id}",
    tag = "profile",
    params(("list_id" = Uuid, Path, description = "List id"), PageQuery),
    responses(
        (status = 200, description = "The list", body = ListDto),
        (status = 401, description = "`unauthorized`: an invalid token (no token is fine)"),
        (status = 404, description = "`not_found`: no such list, or it is hidden"),
        (status = 422, description = "`validation`: bad page"),
    )
)]
pub(crate) async fn list(
    State(service): State<ProfileService>,
    actor: Option<Actor>,
    list_path: ListPath,
    query: Result<Query<PageQuery>, QueryRejection>,
) -> Result<Json<ListDto>, AppError> {
    let Query(query) = query.map_err(bad_query)?;
    let view = service
        .visible_list(actor.as_ref(), list_id(list_path)?, query.page.unwrap_or(1))
        .await?;
    Ok(Json(view.into()))
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ListSummaryDto {
    id: Uuid,
    title: String,
    description: Option<String>,
    film_count: i64,
    /// The first four films, for the poster preview.
    preview: Vec<ProfileFilmCard>,
}

impl From<ListSummary> for ListSummaryDto {
    fn from(summary: ListSummary) -> Self {
        Self {
            id: summary.id,
            title: summary.title,
            description: summary.description,
            film_count: summary.film_count,
            preview: summary.preview.into_iter().map(Into::into).collect(),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ListsPageDto {
    /// Newest first.
    lists: Vec<ListSummaryDto>,
    page: u32,
    has_more: bool,
    /// Items matching the request's filters, over all pages.
    total: u32,
}

/// The lists of a cinema (FR-07.7, FR-07.8), newest first. Login is optional.
#[utoipa::path(
    get,
    path = "/api/profiles/{username}/lists",
    tag = "profile",
    params(("username" = String, Path, description = "Any case"), PageQuery),
    responses(
        (status = 200, description = "One page of lists", body = ListsPageDto),
        (status = 401, description = "`unauthorized`: an invalid token (no token is fine)"),
        (status = 404, description = "`not_found`: no such user, or the lists are hidden"),
        (status = 422, description = "`validation`: bad page"),
    )
)]
pub(crate) async fn lists(
    State(service): State<ProfileService>,
    actor: Option<Actor>,
    Path(username): Path<String>,
    query: Result<Query<PageQuery>, QueryRejection>,
) -> Result<Json<ListsPageDto>, AppError> {
    let Query(query) = query.map_err(bad_query)?;
    let page = service
        .visible_lists(actor.as_ref(), &username, query.page.unwrap_or(1))
        .await?;
    Ok(Json(ListsPageDto {
        lists: page.items.into_iter().map(Into::into).collect(),
        page: page.page,
        has_more: page.has_more,
        total: page.total,
    }))
}
