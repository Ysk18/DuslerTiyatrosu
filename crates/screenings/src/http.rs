//! HTTP routes of the screenings area (design section 12). `services/api` mounts them under
//! `/api`. Handlers only translate HTTP to use cases; every rule lives in the service.
//!
//! An id in the path that does not parse is `404`, like an id that does not exist (A1): Axum's
//! own rejection would be a plain-text `400` outside the error contract.

use axum::{
    Json, Router,
    extract::{
        Path, Query, State,
        rejection::{PathRejection, QueryRejection},
    },
    http::StatusCode,
    routing::{get, post, put},
};
use kernel::{Actor, AppError, FilmEventId, FilmId, JsonBody, MovieNightId, RoomId};
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::{
    CancelInput, Candidate, CandidateSource, EventCancelReason, FilmEvent, FilmEventChange,
    FilmEventPage, MovieNight, MovieNightPage, MyAttendance, MyNightPart, NewFilmEvent,
    NewMovieNight, NightCancelReason, NightDecision, NightState, NightTimeChange, ScreeningFilm,
    ScreeningPerson, ScreeningPlatform, ScreeningUser, ScreeningsService, domain::PAGE_HINT,
};

/// OpenAPI description of the screenings routes. List every handler under `paths(...)` and every
/// request/response type under `components(schemas(...))`; `services/api` merges it.
#[derive(utoipa::OpenApi)]
#[openapi(
    paths(
        create_night,
        movie_night,
        my_nights,
        room_nights,
        change_night_time,
        cancel_night,
        join_night,
        leave_night,
        add_candidate,
        pick_film,
        vote,
        create_event,
        film_event,
        my_events,
        room_events,
        change_event,
        cancel_event,
        join_event,
        leave_event,
        mark_ticket,
        unmark_ticket,
        tickets,
    ),
    components(schemas(
        NewMovieNight,
        NightTimeChange,
        MovieNight,
        MovieNightPage,
        Candidate,
        CandidateSource,
        NightState,
        NightCancelReason,
        NightDecision,
        CancelInput,
        MyNightPart,
        ScreeningFilm,
        ScreeningPerson,
        ScreeningPlatform,
        ScreeningUser,
        CandidateInput,
        VoteInput,
        NewFilmEvent,
        FilmEventChange,
        FilmEvent,
        FilmEventPage,
        EventCancelReason,
        MyAttendance,
    ))
)]
pub struct ApiDoc;

/// Routes of the screenings area.
pub fn router(service: ScreeningsService) -> Router {
    Router::new()
        .route("/movie-nights", post(create_night))
        .route("/movie-nights/mine", get(my_nights))
        .route(
            "/movie-nights/{id}",
            get(movie_night).patch(change_night_time),
        )
        .route("/movie-nights/{id}/cancel", post(cancel_night))
        .route(
            "/movie-nights/{id}/participation",
            put(join_night).delete(leave_night),
        )
        .route("/movie-nights/{id}/candidates", post(add_candidate))
        .route("/movie-nights/{id}/pick", post(pick_film))
        .route("/movie-nights/{id}/votes/{film}", put(vote))
        .route("/rooms/{room}/movie-nights", get(room_nights))
        .route("/film-events", post(create_event))
        .route("/film-events/tickets", get(tickets))
        .route("/film-events/mine", get(my_events))
        .route("/film-events/{id}", get(film_event).patch(change_event))
        .route("/film-events/{id}/cancel", post(cancel_event))
        .route(
            "/film-events/{id}/participation",
            put(join_event).delete(leave_event),
        )
        .route(
            "/film-events/{id}/ticket",
            put(mark_ticket).delete(unmark_ticket),
        )
        .route("/rooms/{room}/film-events", get(room_events))
        .with_state(service)
}

/// A film to add to a Movie Night (C2).
#[derive(Debug, Deserialize, ToSchema)]
pub struct CandidateInput {
    #[schema(value_type = i64)]
    pub film: FilmId,
}

/// A vote on one candidate (V1).
#[derive(Debug, Deserialize, ToSchema)]
pub struct VoteInput {
    pub yes: bool,
}

type IdPath = Result<Path<Uuid>, PathRejection>;

fn id(path: IdPath) -> Result<Uuid, AppError> {
    path.map(|Path(id)| id).map_err(|_| AppError::NotFound)
}

/// `?page=` of a room's list (SEC-SCR-05).
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub(crate) struct PageQuery {
    /// 1 to 1000; 1 when left out. 20 a page.
    page: Option<u32>,
}

type PageParam = Result<Query<PageQuery>, QueryRejection>;

/// A query that does not parse is `422`, with a fixed text that never quotes it.
fn page(query: PageParam) -> Result<u32, AppError> {
    query
        .map(|Query(query)| query.page.unwrap_or(1))
        .map_err(|_| AppError::Validation(PAGE_HINT.into()))
}

// Movie Nights

/// Plans a Movie Night in a room or a private conversation (FR-13.1, FR-13.2). The creator is
/// the first participant; group suggestions are added.
#[utoipa::path(
    post,
    path = "/api/movie-nights",
    tag = "screenings",
    security(("bearer" = [])),
    request_body = NewMovieNight,
    responses(
        (status = 201, description = "Created", body = MovieNight),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`: no such room for the caller"),
        (status = 422, description = "`validation`: times (N1) or title"),
    )
)]
pub(crate) async fn create_night(
    State(service): State<ScreeningsService>,
    actor: Actor,
    JsonBody(body): JsonBody<NewMovieNight>,
) -> Result<(StatusCode, Json<MovieNight>), AppError> {
    let night = service.create_night(&actor, body).await?;
    Ok((StatusCode::CREATED, Json(night)))
}

/// One Movie Night with its candidates; the caller's own votes only (V2).
#[utoipa::path(
    get,
    path = "/api/movie-nights/{id}",
    tag = "screenings",
    security(("bearer" = [])),
    params(("id" = Uuid, Path, description = "Movie Night id")),
    responses(
        (status = 200, description = "The night", body = MovieNight),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`"),
    )
)]
pub(crate) async fn movie_night(
    State(service): State<ScreeningsService>,
    actor: Actor,
    path: IdPath,
) -> Result<Json<MovieNight>, AppError> {
    let id = MovieNightId(id(path)?);
    Ok(Json(service.movie_night(&actor, id).await?))
}

/// One page of the open Movie Nights the caller takes part in, across the rooms they can open:
/// live first, then by the voting deadline or the start, soonest first; 20 a page (W-HOME-01,
/// M-HOME-01; BG-SCR-01).
#[utoipa::path(
    get,
    path = "/api/movie-nights/mine",
    tag = "screenings",
    security(("bearer" = [])),
    params(PageQuery),
    responses(
        (status = 200, description = "The caller's nights", body = MovieNightPage),
        (status = 401, description = "`unauthorized`"),
        (status = 422, description = "`validation`: a page outside 1 to 1000"),
    )
)]
pub(crate) async fn my_nights(
    State(service): State<ScreeningsService>,
    actor: Actor,
    query: PageParam,
) -> Result<Json<MovieNightPage>, AppError> {
    Ok(Json(service.my_nights(&actor, page(query)?).await?))
}

/// One page of the room's Movie Nights, newest first, 20 a page.
#[utoipa::path(
    get,
    path = "/api/rooms/{room}/movie-nights",
    tag = "screenings",
    security(("bearer" = [])),
    params(("room" = Uuid, Path, description = "Chat room id"), PageQuery),
    responses(
        (status = 200, description = "The nights", body = MovieNightPage),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`: no such room for the caller"),
        (status = 422, description = "`validation`: a page outside 1 to 1000"),
        (status = 404, description = "`not_found`: no such room for the caller"),
    )
)]
pub(crate) async fn room_nights(
    State(service): State<ScreeningsService>,
    actor: Actor,
    path: IdPath,
    query: PageParam,
) -> Result<Json<MovieNightPage>, AppError> {
    let room = RoomId(id(path)?);
    Ok(Json(service.room_nights(&actor, room, page(query)?).await?))
}

/// Moves a Movie Night (FR-13.10): the creator or a room moderator. The voting deadline moves
/// only while voting is open.
#[utoipa::path(
    patch,
    path = "/api/movie-nights/{id}",
    tag = "screenings",
    security(("bearer" = [])),
    params(("id" = Uuid, Path, description = "Movie Night id")),
    request_body = NightTimeChange,
    responses(
        (status = 200, description = "Moved", body = MovieNight),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: not the creator or a room moderator"),
        (status = 404, description = "`not_found`"),
        (status = 409, description = "`conflict`: live, ended or cancelled"),
        (status = 422, description = "`validation`: times (N1, N6)"),
    )
)]
pub(crate) async fn change_night_time(
    State(service): State<ScreeningsService>,
    actor: Actor,
    path: IdPath,
    JsonBody(body): JsonBody<NightTimeChange>,
) -> Result<Json<MovieNight>, AppError> {
    let id = MovieNightId(id(path)?);
    Ok(Json(service.change_night_time(&actor, id, body).await?))
}

/// Cancels a Movie Night that is not live or over (FR-13.10), with an optional note. The body is
/// required: send `{}` for no note.
#[utoipa::path(
    post,
    path = "/api/movie-nights/{id}/cancel",
    tag = "screenings",
    security(("bearer" = [])),
    params(("id" = Uuid, Path, description = "Movie Night id")),
    request_body = CancelInput,
    responses(
        (status = 200, description = "Cancelled", body = MovieNight),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: not the creator or a room moderator"),
        (status = 404, description = "`not_found`"),
        (status = 409, description = "`conflict`: live, ended or already cancelled"),
        (status = 422, description = "`validation`: a malformed body, or the note is too long or blocked by the content filter"),
    )
)]
pub(crate) async fn cancel_night(
    State(service): State<ScreeningsService>,
    actor: Actor,
    path: IdPath,
    JsonBody(body): JsonBody<CancelInput>,
) -> Result<Json<MovieNight>, AppError> {
    let id = MovieNightId(id(path)?);
    Ok(Json(
        service
            .cancel_night(&actor, id, body.note.as_deref())
            .await?,
    ))
}

/// Joins a Movie Night while voting is open (FR-13.3). Joining twice changes nothing.
#[utoipa::path(
    put,
    path = "/api/movie-nights/{id}/participation",
    tag = "screenings",
    security(("bearer" = [])),
    params(("id" = Uuid, Path, description = "Movie Night id")),
    responses(
        (status = 204, description = "Taking part"),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`"),
        (status = 409, description = "`conflict`: voting closed or cancelled"),
    )
)]
pub(crate) async fn join_night(
    State(service): State<ScreeningsService>,
    actor: Actor,
    path: IdPath,
) -> Result<StatusCode, AppError> {
    service.join_night(&actor, MovieNightId(id(path)?)).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Leaves a Movie Night while voting is open, with one's votes (FR-13.3). The last one leaving
/// cancels it.
#[utoipa::path(
    delete,
    path = "/api/movie-nights/{id}/participation",
    tag = "screenings",
    security(("bearer" = [])),
    params(("id" = Uuid, Path, description = "Movie Night id")),
    responses(
        (status = 204, description = "Not taking part"),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`"),
        (status = 409, description = "`conflict`: voting closed or cancelled"),
    )
)]
pub(crate) async fn leave_night(
    State(service): State<ScreeningsService>,
    actor: Actor,
    path: IdPath,
) -> Result<StatusCode, AppError> {
    service.leave_night(&actor, MovieNightId(id(path)?)).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Adds a catalogue film to a Movie Night (FR-13.4): participants, while voting is open.
#[utoipa::path(
    post,
    path = "/api/movie-nights/{id}/candidates",
    tag = "screenings",
    security(("bearer" = [])),
    params(("id" = Uuid, Path, description = "Movie Night id")),
    request_body = CandidateInput,
    responses(
        (status = 204, description = "Added"),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: not a participant"),
        (status = 404, description = "`not_found`"),
        (status = 409, description = "`conflict`: voting closed or cancelled"),
        (status = 422, description = "`validation`: already a candidate, 10 candidates, or not in the catalogue"),
    )
)]
pub(crate) async fn add_candidate(
    State(service): State<ScreeningsService>,
    actor: Actor,
    path: IdPath,
    JsonBody(body): JsonBody<CandidateInput>,
) -> Result<StatusCode, AppError> {
    let id = MovieNightId(id(path)?);
    service.add_candidate(&actor, id, body.film).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Picks the film of a night that closed without a "yes" vote (FR-13.7, V5): the creator, or a
/// room moderator when the creator is no longer in the room, before the start.
#[utoipa::path(
    post,
    path = "/api/movie-nights/{id}/pick",
    tag = "screenings",
    security(("bearer" = [])),
    params(("id" = Uuid, Path, description = "Movie Night id")),
    request_body = CandidateInput,
    responses(
        (status = 204, description = "Picked; the night is scheduled"),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: not the creator, or a room moderator while the creator is in the room"),
        (status = 404, description = "`not_found`"),
        (status = 409, description = "`conflict`: not waiting for a pick, or the start has passed"),
        (status = 422, description = "`validation`: not one of the candidates"),
    )
)]
pub(crate) async fn pick_film(
    State(service): State<ScreeningsService>,
    actor: Actor,
    path: IdPath,
    JsonBody(body): JsonBody<CandidateInput>,
) -> Result<StatusCode, AppError> {
    let id = MovieNightId(id(path)?);
    service.pick_film(&actor, id, body.film).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Votes "yes" or "no" on a candidate (FR-13.5). The same vote again changes nothing.
#[utoipa::path(
    put,
    path = "/api/movie-nights/{id}/votes/{film}",
    tag = "screenings",
    security(("bearer" = [])),
    params(
        ("id" = Uuid, Path, description = "Movie Night id"),
        ("film" = i64, Path, description = "Candidate film id"),
    ),
    request_body = VoteInput,
    responses(
        (status = 204, description = "Voted"),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: not a participant"),
        (status = 404, description = "`not_found`"),
        (status = 409, description = "`conflict`: voting closed or cancelled"),
        (status = 422, description = "`validation`: not a candidate"),
    )
)]
pub(crate) async fn vote(
    State(service): State<ScreeningsService>,
    actor: Actor,
    path: Result<Path<(Uuid, i64)>, PathRejection>,
    JsonBody(body): JsonBody<VoteInput>,
) -> Result<StatusCode, AppError> {
    let Path((id, film)) = path.map_err(|_| AppError::NotFound)?;
    service
        .vote(&actor, MovieNightId(id), FilmId(film), body.yes)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

// Film Events

/// Creates a Film Event in a public or private room (FR-14.1). The creator is the first one
/// going.
#[utoipa::path(
    post,
    path = "/api/film-events",
    tag = "screenings",
    security(("bearer" = [])),
    request_body = NewFilmEvent,
    responses(
        (status = 201, description = "Created", body = FilmEvent),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`: no such room for the caller"),
        (status = 422, description = "`validation`: date, venue, note, link, film or a private conversation"),
    )
)]
pub(crate) async fn create_event(
    State(service): State<ScreeningsService>,
    actor: Actor,
    JsonBody(body): JsonBody<NewFilmEvent>,
) -> Result<(StatusCode, Json<FilmEvent>), AppError> {
    let event = service.create_event(&actor, body).await?;
    Ok((StatusCode::CREATED, Json(event)))
}

/// The caller's ticket cards, the 20 soonest (FR-14.4, SEC-SCR-05).
#[utoipa::path(
    get,
    path = "/api/film-events/tickets",
    tag = "screenings",
    security(("bearer" = [])),
    responses(
        (status = 200, description = "Events the caller has a ticket for", body = [FilmEvent]),
        (status = 401, description = "`unauthorized`"),
    )
)]
pub(crate) async fn tickets(
    State(service): State<ScreeningsService>,
    actor: Actor,
) -> Result<Json<Vec<FilmEvent>>, AppError> {
    Ok(Json(service.tickets(&actor).await?))
}

/// One Film Event (FR-14.2, FR-14.7).
#[utoipa::path(
    get,
    path = "/api/film-events/{id}",
    tag = "screenings",
    security(("bearer" = [])),
    params(("id" = Uuid, Path, description = "Film Event id")),
    responses(
        (status = 200, description = "The event", body = FilmEvent),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`"),
    )
)]
pub(crate) async fn film_event(
    State(service): State<ScreeningsService>,
    actor: Actor,
    path: IdPath,
) -> Result<Json<FilmEvent>, AppError> {
    let id = FilmEventId(id(path)?);
    Ok(Json(service.film_event(&actor, id).await?))
}

/// One page of the Film Events the caller is going to, across the rooms they can open: not
/// cancelled or removed, starting later or at most 36 hours ago, soonest first; 20 a page
/// (W-HOME-01, M-HOME-01; BG-SCR-02).
#[utoipa::path(
    get,
    path = "/api/film-events/mine",
    tag = "screenings",
    security(("bearer" = [])),
    params(PageQuery),
    responses(
        (status = 200, description = "The caller's events", body = FilmEventPage),
        (status = 401, description = "`unauthorized`"),
        (status = 422, description = "`validation`: a page outside 1 to 1000"),
    )
)]
pub(crate) async fn my_events(
    State(service): State<ScreeningsService>,
    actor: Actor,
    query: PageParam,
) -> Result<Json<FilmEventPage>, AppError> {
    Ok(Json(service.my_events(&actor, page(query)?).await?))
}

/// The room's Film Events, latest date first (FR-14.2).
#[utoipa::path(
    get,
    path = "/api/rooms/{room}/film-events",
    tag = "screenings",
    security(("bearer" = [])),
    params(("room" = Uuid, Path, description = "Chat room id"), PageQuery),
    responses(
        (status = 200, description = "The events", body = FilmEventPage),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`: no such room for the caller"),
        (status = 422, description = "`validation`: a page outside 1 to 1000"),
        (status = 404, description = "`not_found`: no such room for the caller"),
    )
)]
pub(crate) async fn room_events(
    State(service): State<ScreeningsService>,
    actor: Actor,
    path: IdPath,
    query: PageParam,
) -> Result<Json<FilmEventPage>, AppError> {
    let room = RoomId(id(path)?);
    Ok(Json(service.room_events(&actor, room, page(query)?).await?))
}

/// Changes a Film Event before it starts (FR-14.6). The edit form is sent whole: a link left
/// out is removed.
#[utoipa::path(
    patch,
    path = "/api/film-events/{id}",
    tag = "screenings",
    security(("bearer" = [])),
    params(("id" = Uuid, Path, description = "Film Event id")),
    request_body = FilmEventChange,
    responses(
        (status = 200, description = "Changed", body = FilmEvent),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: not the creator or a room moderator"),
        (status = 404, description = "`not_found`"),
        (status = 409, description = "`conflict`: started or cancelled"),
        (status = 422, description = "`validation`: date, venue, note or link"),
    )
)]
pub(crate) async fn change_event(
    State(service): State<ScreeningsService>,
    actor: Actor,
    path: IdPath,
    JsonBody(body): JsonBody<FilmEventChange>,
) -> Result<Json<FilmEvent>, AppError> {
    let id = FilmEventId(id(path)?);
    Ok(Json(service.change_event(&actor, id, body).await?))
}

/// Cancels a Film Event before it starts (FR-14.6), with an optional note. The body is required:
/// send `{}` for no note.
#[utoipa::path(
    post,
    path = "/api/film-events/{id}/cancel",
    tag = "screenings",
    security(("bearer" = [])),
    params(("id" = Uuid, Path, description = "Film Event id")),
    request_body = CancelInput,
    responses(
        (status = 200, description = "Cancelled", body = FilmEvent),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: not the creator or a room moderator"),
        (status = 404, description = "`not_found`"),
        (status = 409, description = "`conflict`: started or already cancelled"),
        (status = 422, description = "`validation`: a malformed body, or the note is too long or blocked by the content filter"),
    )
)]
pub(crate) async fn cancel_event(
    State(service): State<ScreeningsService>,
    actor: Actor,
    path: IdPath,
    JsonBody(body): JsonBody<CancelInput>,
) -> Result<Json<FilmEvent>, AppError> {
    let id = FilmEventId(id(path)?);
    Ok(Json(
        service
            .cancel_event(&actor, id, body.note.as_deref())
            .await?,
    ))
}

/// "Going" until the start (FR-14.3). Joining twice changes nothing.
#[utoipa::path(
    put,
    path = "/api/film-events/{id}/participation",
    tag = "screenings",
    security(("bearer" = [])),
    params(("id" = Uuid, Path, description = "Film Event id")),
    responses(
        (status = 204, description = "Going"),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`"),
        (status = 409, description = "`conflict`: started or cancelled"),
    )
)]
pub(crate) async fn join_event(
    State(service): State<ScreeningsService>,
    actor: Actor,
    path: IdPath,
) -> Result<StatusCode, AppError> {
    service.join_event(&actor, FilmEventId(id(path)?)).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// "Not going" until the start; drops the ticket mark (FR-14.3).
#[utoipa::path(
    delete,
    path = "/api/film-events/{id}/participation",
    tag = "screenings",
    security(("bearer" = [])),
    params(("id" = Uuid, Path, description = "Film Event id")),
    responses(
        (status = 204, description = "Not going"),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`"),
        (status = 409, description = "`conflict`: started or cancelled"),
    )
)]
pub(crate) async fn leave_event(
    State(service): State<ScreeningsService>,
    actor: Actor,
    path: IdPath,
) -> Result<StatusCode, AppError> {
    service.leave_event(&actor, FilmEventId(id(path)?)).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// "I have a ticket" (FR-14.4).
#[utoipa::path(
    put,
    path = "/api/film-events/{id}/ticket",
    tag = "screenings",
    security(("bearer" = [])),
    params(("id" = Uuid, Path, description = "Film Event id")),
    responses(
        (status = 204, description = "Marked"),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: not going"),
        (status = 404, description = "`not_found`"),
    )
)]
pub(crate) async fn mark_ticket(
    State(service): State<ScreeningsService>,
    actor: Actor,
    path: IdPath,
) -> Result<StatusCode, AppError> {
    service
        .set_ticket(&actor, FilmEventId(id(path)?), true)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Undoes "I have a ticket" (FR-14.4).
#[utoipa::path(
    delete,
    path = "/api/film-events/{id}/ticket",
    tag = "screenings",
    security(("bearer" = [])),
    params(("id" = Uuid, Path, description = "Film Event id")),
    responses(
        (status = 204, description = "Unmarked"),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: not going"),
        (status = 404, description = "`not_found`"),
    )
)]
pub(crate) async fn unmark_ticket(
    State(service): State<ScreeningsService>,
    actor: Actor,
    path: IdPath,
) -> Result<StatusCode, AppError> {
    service
        .set_ticket(&actor, FilmEventId(id(path)?), false)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
