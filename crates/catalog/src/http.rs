//! `/api/films`, `/api/people`, `/api/genres`, `/api/releases/upcoming`: the public catalogue
//! routes (WBS-5.2, design `docs/superpowers/specs/2026-11-21-catalog-film-api-design.md`;
//! WBS-6.1, design `docs/superpowers/specs/2026-11-25-catalog-upcoming-releases-design.md`).
//! Every route is anonymous: the answers do not depend on who asks.

use axum::{
    Json, Router,
    extract::{FromRequestParts, Path, Query, State},
    http::request::Parts,
    routing::get,
};
use kernel::{AppError, FilmId, PersonId};
use serde::Serialize;
use utoipa::ToSchema;

use crate::{
    ActedFilm, CastMember, CatalogService, FetchClient, FilmCard, FilmCards, FilmPage, Genre,
    PersonCard, PersonPage, PlatformLink, UpcomingFilm, UpcomingFilms, UpcomingRelease, WatchKind,
    domain, jobs,
};

/// OpenAPI description of the catalog routes. List every handler under `paths(...)` and every
/// request/response type under `components(schemas(...))`; `services/api` merges it.
#[derive(utoipa::OpenApi)]
#[openapi(
    paths(
        search_films,
        search_people,
        film,
        person,
        genres,
        upcoming,
        upcoming_genres
    ),
    components(schemas(
        FilmCardDto,
        FilmCardsDto,
        PersonCardDto,
        GenreDto,
        FilmPageDto,
        FilmInfoDto,
        DirectorDto,
        FilmDetailsDto,
        CastMemberDto,
        PlatformDto,
        PersonPageDto,
        ActedFilmDto,
        UpcomingFilmDto,
        UpcomingFilmsDto,
        WatchKind,
        UpcomingReleaseDto,
    ))
)]
pub struct ApiDoc;

/// Routes of the catalog area. `services/api` mounts them under `/api`.
pub fn router(service: CatalogService) -> Router {
    Router::<CatalogService>::new()
        .route("/films", get(search_films))
        .route("/films/{id}", get(film))
        .route("/people", get(search_people))
        .route("/people/{id}", get(person))
        .route("/genres", get(genres))
        .route("/releases/upcoming", get(upcoming))
        .route("/releases/upcoming/genres", get(upcoming_genres))
        .with_state(service)
}

/// The [`FetchClient`] extension `services/api` adds to every request; without it the default,
/// one client for everybody: a route outside its limits middleware gives all visitors together one
/// share of the fetches.
impl<S: Send + Sync> FromRequestParts<S> for FetchClient {
    type Rejection = std::convert::Infallible;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        Ok(parts.extensions.get().cloned().unwrap_or_default())
    }
}

// Query strings are read as plain pairs, which never fails to parse, so every bad value reaches
// `domain` and answers with the error contract (`422 validation`), not axum's plain-text 400.
// Path ids are read as text: anything that is not a TMDB id is simply "not found".

/// Films matching a search and filters, one page of 20 (FR-05.5, FR-05.6).
#[utoipa::path(
    get,
    path = "/api/films",
    tag = "catalog",
    params(
        ("q" = Option<String>, Query, description = "Title search, at most 100 characters"),
        ("genre" = Option<String>, Query, description = "Genre id; repeat or comma-separate to combine several (see `genre_match`)"),
        ("genre_match" = Option<String>, Query, description = "`any` (default) or `all`: how several genres combine"),
        ("year_from" = Option<i32>, Query, description = "First release year"),
        ("year_to" = Option<i32>, Query, description = "Last release year"),
        ("director" = Option<i64>, Query, description = "Person id of a director"),
        ("actor" = Option<i64>, Query, description = "Person id of an actor"),
        ("sort" = Option<String>, Query, description = "`relevance` (default), `newest` or `rating`"),
        ("page" = Option<u32>, Query, description = "1 to 50, default 1"),
    ),
    responses(
        (status = 200, description = "One page of films", body = FilmCardsDto),
        (status = 422, description = "`validation`"),
    )
)]
pub(crate) async fn search_films(
    State(service): State<CatalogService>,
    Query(query): Query<Vec<(String, String)>>,
) -> Result<Json<FilmCardsDto>, AppError> {
    Ok(Json(service.search_films(&query).await?.into()))
}

/// People whose name matches, at most 20 (FR-05.5); with `role` only those credited as that in
/// the catalogue, for the Director and Actor filters (FR-05.6).
#[utoipa::path(
    get,
    path = "/api/people",
    tag = "catalog",
    params(
        ("q" = String, Query, description = "Name search, 1 to 100 characters"),
        ("role" = Option<String>, Query, description = "`director` or `actor`; everyone without it"),
    ),
    responses(
        (status = 200, description = "Matching people", body = Vec<PersonCardDto>),
        (status = 422, description = "`validation`"),
    )
)]
pub(crate) async fn search_people(
    State(service): State<CatalogService>,
    Query(query): Query<Vec<(String, String)>>,
) -> Result<Json<Vec<PersonCardDto>>, AppError> {
    let text = query_value(&query, "q").unwrap_or_default();
    let role = domain::person_role(query_value(&query, "role"))?;
    let people = service.search_people(text, role).await?;
    Ok(Json(people.into_iter().map(Into::into).collect()))
}

/// The film page with "Where to watch" for one country (FR-05.3, FR-05.7, FR-05.11).
#[utoipa::path(
    get,
    path = "/api/films/{id}",
    tag = "catalog",
    params(
        ("id" = i64, Path, description = "TMDB film id"),
        ("country" = Option<String>, Query, description = "ISO 3166-1 code, default TR"),
    ),
    responses(
        (status = 200, description = "The film page", body = FilmPageDto),
        (status = 404, description = "`not_found`"),
        (status = 422, description = "`validation`: invalid country"),
    )
)]
pub(crate) async fn film(
    State(service): State<CatalogService>,
    client: FetchClient,
    Path(id): Path<String>,
    Query(query): Query<Vec<(String, String)>>,
) -> Result<Json<FilmPageDto>, AppError> {
    let id = domain::parse_id(&id).ok_or(AppError::NotFound)?;
    let page = service
        .film_page(FilmId(id), query_value(&query, "country"), &client)
        .await?;
    let upcoming = service
        .upcoming_release(FilmId(id), jobs::today_in_istanbul())
        .await?;
    Ok(Json(FilmPageDto {
        upcoming: upcoming.map(Into::into),
        ..page.into()
    }))
}

/// The person page with the filmography (FR-05.4).
#[utoipa::path(
    get,
    path = "/api/people/{id}",
    tag = "catalog",
    params(("id" = i64, Path, description = "TMDB person id")),
    responses(
        (status = 200, description = "The person page", body = PersonPageDto),
        (status = 404, description = "`not_found`"),
    )
)]
pub(crate) async fn person(
    State(service): State<CatalogService>,
    client: FetchClient,
    Path(id): Path<String>,
) -> Result<Json<PersonPageDto>, AppError> {
    let id = domain::parse_id(&id).ok_or(AppError::NotFound)?;
    Ok(Json(
        service.person_page(PersonId(id), &client).await?.into(),
    ))
}

/// The genres "Coming Soon" has films for, by name (FR-06.4).
#[utoipa::path(
    get,
    path = "/api/releases/upcoming/genres",
    tag = "catalog",
    responses((status = 200, description = "Genres", body = Vec<GenreDto>))
)]
pub(crate) async fn upcoming_genres(
    State(service): State<CatalogService>,
) -> Result<Json<Vec<GenreDto>>, AppError> {
    let genres = service.upcoming_genres(jobs::today_in_istanbul()).await?;
    Ok(Json(genres.into_iter().map(Into::into).collect()))
}

/// Every genre, by name (FR-05.6).
#[utoipa::path(
    get,
    path = "/api/genres",
    tag = "catalog",
    responses((status = 200, description = "Genres", body = Vec<GenreDto>))
)]
pub(crate) async fn genres(
    State(service): State<CatalogService>,
) -> Result<Json<Vec<GenreDto>>, AppError> {
    let genres = service.genres().await?;
    Ok(Json(genres.into_iter().map(Into::into).collect()))
}

/// "Coming Soon": upcoming films from today (Istanbul) on, 20 per page (FR-06.2–FR-06.5): by date
/// (Turkish when known, else worldwide), month by month; in each month the films with a Turkish
/// date first, then nearest first, then by popularity (UI-053). The films without a poster yet
/// come after all the others, in the same order.
#[utoipa::path(
    get,
    path = "/api/releases/upcoming",
    tag = "catalog",
    params(
        ("genre" = Option<i32>, Query, description = "Only films of this genre id"),
        ("page" = Option<u32>, Query, description = "1 to 50, default 1"),
    ),
    responses(
        (status = 200, description = "One page of upcoming films", body = UpcomingFilmsDto),
        (status = 422, description = "`validation`"),
    )
)]
pub(crate) async fn upcoming(
    State(service): State<CatalogService>,
    Query(query): Query<Vec<(String, String)>>,
) -> Result<Json<UpcomingFilmsDto>, AppError> {
    let films = service.upcoming(&query, jobs::today_in_istanbul()).await?;
    Ok(Json(films.into()))
}

/// The last value of `key`, if any.
fn query_value<'a>(query: &'a [(String, String)], key: &str) -> Option<&'a str> {
    query
        .iter()
        .rev()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.as_str())
}

/// A film in a list. Image paths are TMDB paths (`/abc.jpg`); clients build the CDN URL.
#[derive(Serialize, ToSchema)]
pub struct FilmCardDto {
    id: i64,
    title: String,
    original_title: String,
    release_year: Option<i32>,
    poster_path: Option<String>,
    genres: Vec<String>,
    /// In credit order; empty when the film's details are not stored.
    directors: Vec<DirectorDto>,
}

impl From<FilmCard> for FilmCardDto {
    fn from(card: FilmCard) -> Self {
        Self {
            id: card.id.0,
            title: card.title,
            original_title: card.original_title,
            release_year: card.release_year,
            poster_path: card.poster_path,
            genres: card.genres,
            directors: card.directors.into_iter().map(Into::into).collect(),
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct FilmCardsDto {
    films: Vec<FilmCardDto>,
    page: u32,
    /// Another page follows.
    has_more: bool,
    /// Films matching the search and filters, all pages together (only the first 50 pages can be
    /// read).
    total: u64,
}

impl From<FilmCards> for FilmCardsDto {
    fn from(cards: FilmCards) -> Self {
        Self {
            films: cards.films.into_iter().map(Into::into).collect(),
            page: cards.page,
            has_more: cards.has_more,
            total: cards.total,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct PersonCardDto {
    id: i64,
    name: String,
    profile_path: Option<String>,
    /// TMDB's department, for example `Directing` or `Acting`.
    known_for_department: Option<String>,
}

impl From<PersonCard> for PersonCardDto {
    fn from(person: PersonCard) -> Self {
        Self {
            id: person.id.0,
            name: person.name,
            profile_path: person.profile_path,
            known_for_department: person.known_for_department,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct GenreDto {
    id: i32,
    name: String,
}

impl From<Genre> for GenreDto {
    fn from(genre: Genre) -> Self {
        Self {
            id: genre.id,
            name: genre.name,
        }
    }
}

/// The film page. Show the TMDB attribution with it, and the JustWatch attribution under
/// "Where to watch" (NFR-28).
#[derive(Serialize, ToSchema)]
pub struct FilmPageDto {
    film: FilmInfoDto,
    /// `null`: the details cannot be loaded right now; show the film with a notice (NFR-21).
    details: Option<FilmDetailsDto>,
    /// The release still ahead; `null` for a film that is out.
    upcoming: Option<UpcomingReleaseDto>,
}

/// Show `release_date` as "Releases in Turkey on …" when `turkish_date` (FR-06.3).
#[derive(Serialize, ToSchema)]
pub struct UpcomingReleaseDto {
    /// `YYYY-MM-DD`
    release_date: String,
    /// `release_date` is the Turkish release date, else the primary one.
    turkish_date: bool,
    /// Already out in another country: it can be logged and rated. `false`: it cannot yet.
    released: bool,
}

impl From<UpcomingRelease> for UpcomingReleaseDto {
    fn from(release: UpcomingRelease) -> Self {
        Self {
            release_date: release.date.to_string(),
            turkish_date: release.turkish_date,
            released: release.released,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct FilmInfoDto {
    id: i64,
    title: String,
    original_title: String,
    release_year: Option<i32>,
    poster_path: Option<String>,
    genres: Vec<String>,
    runtime_minutes: Option<i32>,
    directors: Vec<DirectorDto>,
    /// `YYYY-MM-DD`: the Turkish release date when known, else TMDB's primary date; `null` when
    /// TMDB has neither. Same rule as Coming Soon.
    #[schema(format = Date)]
    release_date: Option<String>,
    /// `release_date` is the Turkish release date (else show "worldwide date").
    turkish_date: bool,
    /// `release_date` is after today in Istanbul: show the "Releases in Turkey on …" banner.
    upcoming: bool,
}

#[derive(Serialize, ToSchema)]
pub struct DirectorDto {
    id: i64,
    name: String,
}

impl From<crate::Director> for DirectorDto {
    fn from(director: crate::Director) -> Self {
        Self {
            id: director.id.0,
            name: director.name,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct FilmDetailsDto {
    overview: String,
    backdrop_path: Option<String>,
    /// The directors with their photos, in credit order (`character` is `null`). The film's
    /// `directors` carry no photo; the film page shows these first in its cast row.
    directors: Vec<CastMemberDto>,
    /// Main cast in billing order, at most 15.
    cast: Vec<CastMemberDto>,
    /// Netflix, Prime Video, Disney+, Apple TV, HBO Max and MUBI only, in that order; empty: hide
    /// "Where to watch" (FR-05.11).
    platforms: Vec<PlatformDto>,
}

#[derive(Serialize, ToSchema)]
pub struct CastMemberDto {
    id: i64,
    name: String,
    character: Option<String>,
    profile_path: Option<String>,
}

#[derive(Serialize, ToSchema)]
pub struct PlatformDto {
    /// `netflix`, `prime_video`, `disney_plus`, `apple_tv`, `hbo_max` or `mubi`: picks the icon.
    key: String,
    name: String,
    /// The platform's website on a search for the film (FR-05.8); the mobile app opens the
    /// platform's app on it where it can (FR-05.9).
    search_url: String,
    /// How the film is offered on this platform in the country, in the order stream, rent, buy; at
    /// least one. Group the icons by it (a platform can appear in several groups).
    kinds: Vec<WatchKind>,
    /// TMDB logo path (`/abc.png`) of the platform's main provider in this country; `null`: use the
    /// client's own icon for `key`.
    logo_path: Option<String>,
}

impl From<FilmPage> for FilmPageDto {
    fn from(page: FilmPage) -> Self {
        let film = page.film;
        Self {
            film: FilmInfoDto {
                id: film.id.0,
                title: film.title,
                original_title: film.original_title,
                release_year: film.release_year,
                poster_path: film.poster_path,
                genres: film.genres,
                runtime_minutes: film.runtime_minutes,
                directors: film.directors.into_iter().map(Into::into).collect(),
                release_date: film.release_date.map(|date| date.to_string()),
                turkish_date: film.turkish_date,
                upcoming: domain::is_upcoming(film.release_date, jobs::today_in_istanbul()),
            },
            // The route adds it: it depends on the day.
            upcoming: None,
            details: page.details.map(|details| FilmDetailsDto {
                overview: details.overview,
                backdrop_path: details.backdrop_path,
                directors: details.directors.into_iter().map(Into::into).collect(),
                cast: details.cast.into_iter().map(Into::into).collect(),
                platforms: details.platforms.into_iter().map(Into::into).collect(),
            }),
        }
    }
}

impl From<CastMember> for CastMemberDto {
    fn from(member: CastMember) -> Self {
        Self {
            id: member.id.0,
            name: member.name,
            character: member.character,
            profile_path: member.profile_path,
        }
    }
}

impl From<PlatformLink> for PlatformDto {
    fn from(link: PlatformLink) -> Self {
        Self {
            key: link.platform.key().to_owned(),
            name: link.platform.name().to_owned(),
            search_url: link.search_url,
            kinds: link.kinds,
            logo_path: link.logo_path,
        }
    }
}

/// The person page. The filmography lists every film of the catalogue the person directed or
/// acted in, newest first, at most 300 each.
#[derive(Serialize, ToSchema)]
pub struct PersonPageDto {
    id: i64,
    name: String,
    /// TMDB's department, for example `Directing` or `Acting`; `null` when TMDB gives none.
    known_for_department: Option<String>,
    /// Empty until fetched from TMDB, or when TMDB has none in Turkish.
    biography: String,
    profile_path: Option<String>,
    /// `YYYY-MM-DD`
    birthday: Option<String>,
    deathday: Option<String>,
    /// Newest release first.
    directed: Vec<FilmCardDto>,
    /// Newest release first.
    acted: Vec<ActedFilmDto>,
}

#[derive(Serialize, ToSchema)]
pub struct ActedFilmDto {
    film: FilmCardDto,
    character: Option<String>,
}

impl From<PersonPage> for PersonPageDto {
    fn from(page: PersonPage) -> Self {
        Self {
            id: page.id.0,
            name: page.name,
            known_for_department: page.known_for_department,
            biography: page.biography,
            profile_path: page.profile_path,
            birthday: page.birthday,
            deathday: page.deathday,
            directed: page.directed.into_iter().map(Into::into).collect(),
            acted: page.acted.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<ActedFilm> for ActedFilmDto {
    fn from(acted: ActedFilm) -> Self {
        Self {
            film: acted.film.into(),
            character: acted.character,
        }
    }
}

/// A film on "Coming Soon". Show `release_date` with a "not the Turkish date" note when
/// `turkish_date` is `false` (FR-06.3).
#[derive(Serialize, ToSchema)]
pub struct UpcomingFilmDto {
    id: i64,
    title: String,
    original_title: String,
    poster_path: Option<String>,
    genres: Vec<String>,
    /// `YYYY-MM-DD`: the Turkish release date when known, else the primary release date.
    #[schema(format = Date)]
    release_date: String,
    /// `release_date` is the Turkish release date.
    turkish_date: bool,
}

impl From<UpcomingFilm> for UpcomingFilmDto {
    fn from(film: UpcomingFilm) -> Self {
        Self {
            id: film.id.0,
            title: film.title,
            original_title: film.original_title,
            poster_path: film.poster_path,
            genres: film.genres,
            release_date: film.release_date.to_string(),
            turkish_date: film.turkish_date,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct UpcomingFilmsDto {
    films: Vec<UpcomingFilmDto>,
    page: u32,
    /// Another page follows.
    has_more: bool,
}

impl From<UpcomingFilms> for UpcomingFilmsDto {
    fn from(films: UpcomingFilms) -> Self {
        Self {
            films: films.films.into_iter().map(Into::into).collect(),
            page: films.page,
            has_more: films.has_more,
        }
    }
}
