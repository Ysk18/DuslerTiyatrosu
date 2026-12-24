//! Background jobs of the catalog area. `services/api` runs or schedules them.

use std::{
    collections::HashSet,
    time::{SystemTime, UNIX_EPOCH},
};

use futures::{StreamExt, stream};
use sqlx::PgPool;

use crate::{
    domain::{self, CleanupAction, ProviderKind, ReleaseSlice},
    screen::FilmTextScreen,
    store::{self, CreditRow, DetailsRows, FilmProviderRow, FilmRow, PersonRow, ProviderRow},
    tmdb::{DiscoverFilm, DiscoverQuery, MovieDetails, TmdbClient, TmdbError, UpcomingQuery},
};

/// Details requests in flight at once; the client's throttle still caps the request rate.
const DETAILS_CONCURRENCY: usize = 8;

#[derive(Debug, thiserror::Error)]
pub enum ImportError {
    #[error(transparent)]
    Tmdb(#[from] TmdbError),
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

/// What the initial import covers. The defaults are the catalogue of FR-05.13 and FR-05.14.
#[derive(Debug, Clone)]
pub struct ImportOptions {
    pub first_year: i32,
    pub last_year: i32,
    /// The most popular films whose details are always kept.
    pub permanent_top: i64,
}

impl Default for ImportOptions {
    fn default() -> Self {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |elapsed| i64::try_from(elapsed.as_secs()).unwrap_or(0));
        Self {
            first_year: domain::FIRST_RELEASE_YEAR,
            // Announced films a year ahead are part of "Coming Soon".
            last_year: domain::year_of_unix_seconds(now) + 1,
            permanent_top: domain::PERMANENT_TOP_FILMS,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ImportReport {
    /// Film list rows written.
    pub films: u64,
    /// Films whose details were stored.
    pub details: u64,
    /// Films whose details could not be fetched or stored (logged, the run continues).
    pub details_failed: u64,
    /// People rows written.
    pub people: u64,
}

/// Initial import (WBS-5.1, FR-05.1, FR-05.13, FR-05.14): fills the film list from TMDB and
/// stores the permanent details of the most popular films and the Turkish films. The run is
/// recorded in `catalog.import_runs`; it fails only when the film list cannot be built.
pub async fn initial_import(
    db: &PgPool,
    tmdb: &TmdbClient,
    options: &ImportOptions,
) -> Result<ImportReport, ImportError> {
    let run = store::start_import_run(db, "initial").await?;
    let mut report = ImportReport::default();
    let result = run_initial_import(db, tmdb, options, &mut report).await;

    let error = result.as_ref().err().map(ToString::to_string);
    store::finish_import_run(db, run, report.films, report.people, error.as_deref()).await?;
    match &result {
        Ok(()) => tracing::info!(?report, "initial TMDB import finished"),
        Err(error) => tracing::error!(%error, ?report, "initial TMDB import failed"),
    }
    result.map(|()| report)
}

async fn run_initial_import(
    db: &PgPool,
    tmdb: &TmdbClient,
    options: &ImportOptions,
    report: &mut ImportReport,
) -> Result<(), ImportError> {
    let genres: Vec<(i32, String)> = tmdb
        .genres()
        .await?
        .into_iter()
        .map(|genre| (genre.id, genre.name))
        .collect();
    store::upsert_genres(db, &genres).await?;

    let mut turkish_ids = HashSet::new();
    for year in options.first_year..=options.last_year {
        let slice = ReleaseSlice::Year(year);
        report.films += import_list(db, tmdb, slice, domain::MIN_VOTES, None, &mut |_| {}).await?;
        report.films += import_list(
            db,
            tmdb,
            slice,
            domain::MIN_VOTES_TURKISH,
            Some("tr"),
            &mut |id| {
                turkish_ids.insert(id);
            },
        )
        .await?;
        tracing::debug!(year, films = report.films, "film list imported");
    }

    let mut permanent: Vec<i64> = store::most_popular_film_ids(db, options.permanent_top).await?;
    let mut seen: HashSet<i64> = permanent.iter().copied().collect();
    permanent.extend(turkish_ids.into_iter().filter(|id| seen.insert(*id)));
    tracing::info!(films = permanent.len(), "importing permanent film details");

    let mut results = stream::iter(permanent)
        .map(|id| async move { (id, import_details(db, tmdb, id, true).await) })
        .buffer_unordered(DETAILS_CONCURRENCY);
    while let Some((id, result)) = results.next().await {
        match result {
            Ok(people) => {
                report.details += 1;
                report.people += people;
            }
            Err(error) => {
                report.details_failed += 1;
                tracing::warn!(film_id = id, %error, "film details not imported");
            }
        }
    }
    Ok(())
}

/// Imports every discover page of one release slice, splitting a year into months when TMDB
/// has more pages than it returns. Returns the number of film rows written.
async fn import_list(
    db: &PgPool,
    tmdb: &TmdbClient,
    slice: ReleaseSlice,
    min_votes: u32,
    original_language: Option<&str>,
    on_film: &mut (dyn FnMut(i64) + Send),
) -> Result<u64, ImportError> {
    let query = DiscoverQuery {
        min_votes,
        min_runtime_minutes: domain::MIN_RUNTIME_MINUTES,
        original_language: original_language.map(str::to_owned),
        from_date: slice.first_day(),
        to_date: slice.last_day(),
    };

    let first = tmdb.discover(&query, 1).await?;
    let months = slice.split();
    if first.total_pages > domain::MAX_DISCOVER_PAGES && !months.is_empty() {
        let mut written = 0;
        for month in months {
            written += Box::pin(import_list(
                db,
                tmdb,
                month,
                min_votes,
                original_language,
                on_film,
            ))
            .await?;
        }
        return Ok(written);
    }

    let last_page = first.total_pages.min(domain::MAX_DISCOVER_PAGES);
    let mut written = write_page(db, first.results, on_film).await?;
    for page in 2..=last_page {
        let results = tmdb.discover(&query, page).await?.results;
        written += write_page(db, results, on_film).await?;
    }
    Ok(written)
}

async fn write_page(
    db: &PgPool,
    films: Vec<DiscoverFilm>,
    on_film: &mut (dyn FnMut(i64) + Send),
) -> Result<u64, ImportError> {
    let rows: Vec<FilmRow> = films
        .into_iter()
        .map(|film| {
            on_film(film.id);
            film_row(film)
        })
        .collect();
    Ok(store::upsert_films(db, &rows).await?)
}

fn film_row(film: DiscoverFilm) -> FilmRow {
    FilmRow {
        id: film.id,
        title: film.title,
        original_title: film.original_title,
        release_date: film.release_date.as_deref().and_then(domain::date_part),
        poster_path: film.poster_path,
        genre_ids: film.genre_ids,
        popularity: film.popularity,
        vote_average: film.vote_average,
        vote_count: film.vote_count,
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UpcomingReport {
    /// Films left out or taken off because the text screen refused their text (SEC-CAT-06).
    pub refused: u64,
    /// Films on tonight's "Coming Soon" list.
    pub listed: u64,
    /// Films the sync added to the film list tonight.
    pub added: u64,
    /// Tracked films refreshed from TMDB.
    pub refreshed: u64,
    /// Tracked films that could not be refreshed (logged, the run continues).
    pub refresh_failed: u64,
    /// People rows written by the refreshes.
    pub people: u64,
    /// What the clean-up after the refresh did.
    pub cleanup: CleanupReport,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CleanupReport {
    /// Films deleted with their details.
    pub deleted: u64,
    /// Films kept because another area uses them; tried again the next night.
    pub in_use: u64,
    /// Films that reached `MIN_VOTES` and stay as normal catalogue films.
    pub kept_as_catalogue: u64,
}

impl ImportError {
    /// How long a page waits before it repeats an on-demand fetch that failed with this error.
    pub(crate) fn retry_minutes(&self) -> i32 {
        match self {
            Self::Tmdb(error) if error.is_not_found() => domain::RETRY_UNKNOWN_MINUTES,
            _ => domain::RETRY_FAILED_FETCH_MINUTES,
        }
    }
}

/// What one run of the details clean-up removed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EvictionReport {
    /// Films whose details were trimmed to the runtime and the directors; the films stay listed.
    pub details: u64,
    /// People left without credits, deleted with them.
    pub people: u64,
}

/// Today's date in Istanbul (UTC+3 all year), the "today" of "Coming Soon" and the release
/// reminders.
pub fn today_in_istanbul() -> time::Date {
    let istanbul = time::UtcOffset::from_hms(3, 0, 0).unwrap_or(time::UtcOffset::UTC);
    time::OffsetDateTime::now_utc().to_offset(istanbul).date()
}

/// The upcoming sync (WBS-6.1, FR-06.1, FR-06.8; design
/// `docs/superpowers/specs/2026-11-25-catalog-upcoming-releases-design.md` §3–§4): builds
/// tonight's "Coming Soon" list from TMDB, then refreshes every tracked film (row, details and
/// Turkish date). Recorded in `catalog.import_runs` as `upcoming`. It fails only when a list
/// cannot be read, and then the previous list stays. Anyone can add a film to TMDB, so a film
/// whose title or overview `screen` refuses is not listed and its text is not stored.
pub async fn upcoming_sync(
    db: &PgPool,
    tmdb: &TmdbClient,
    today: time::Date,
    screen: &dyn FilmTextScreen,
) -> Result<UpcomingReport, ImportError> {
    let run = store::start_import_run(db, "upcoming").await?;
    let mut report = UpcomingReport::default();
    let result = run_upcoming_sync(db, tmdb, today, screen, &mut report).await;

    let error = result.as_ref().err().map(ToString::to_string);
    store::finish_import_run(db, run, report.listed, report.people, error.as_deref()).await?;
    match &result {
        Ok(()) => tracing::info!(?report, "upcoming sync finished"),
        Err(error) => tracing::error!(%error, ?report, "upcoming sync failed"),
    }
    result.map(|()| report)
}

async fn run_upcoming_sync(
    db: &PgPool,
    tmdb: &TmdbClient,
    today: time::Date,
    screen: &dyn FilmTextScreen,
    report: &mut UpcomingReport,
) -> Result<(), ImportError> {
    let last_day = today.saturating_add(time::Duration::days(domain::UPCOMING_WINDOW_DAYS));
    let turkish = upcoming_list(tmdb, Some("TR"), today, last_day, domain::UPCOMING_TR_TOP).await?;
    let world = upcoming_list(tmdb, None, today, last_day, domain::UPCOMING_WORLD_TOP).await?;

    let mut seen = HashSet::new();
    let listed: Vec<FilmRow> = turkish
        .into_iter()
        .chain(world)
        .filter(|film| seen.insert(film.id))
        .filter(|film| {
            let allowed = allows(
                screen,
                film.id,
                [&film.title, &film.original_title, &film.overview],
            );
            report.refused += u64::from(!allowed);
            allowed
        })
        .map(film_row)
        .collect();
    report.listed = listed.len() as u64;
    report.added = store::save_upcoming_list(db, &listed, today).await?;

    let tracked = store::tracked_upcoming_films(db).await?;
    let mut results = stream::iter(tracked)
        .map(|(id, added)| async move { (id, refresh_film(db, tmdb, id, added, screen).await) })
        .buffer_unordered(DETAILS_CONCURRENCY);
    while let Some((id, result)) = results.next().await {
        match result {
            Ok(Some(people)) => {
                report.refreshed += 1;
                report.people += people;
            }
            Ok(None) => report.refused += 1,
            Err(error) => {
                report.refresh_failed += 1;
                tracing::warn!(film_id = id, %error, "upcoming film not refreshed");
            }
        }
    }
    report.cleanup = upcoming_cleanup(db, today).await?;
    Ok(())
}

/// Whether `screen` allows every text of a film. A refusal is logged with the film's id only.
fn allows(screen: &dyn FilmTextScreen, film_id: i64, texts: [&str; 3]) -> bool {
    let allowed = texts.iter().all(|text| screen.allows(text));
    if !allowed {
        tracing::warn!(
            film_id,
            "upcoming film refused: its text does not pass the filter"
        );
    }
    allowed
}

/// Clean-up of the upcoming films nobody uses (design §5, SEC-CAT-04), run at the end of every
/// upcoming sync. Only films the sync added and that are off tonight's list are candidates:
/// after [`domain::UPCOMING_DROP_DAYS`] off the list before their release, or
/// [`domain::UPCOMING_KEEP_AFTER_RELEASE_DAYS`] after it, a film is deleted, unless another
/// area uses it (the database refuses), or kept as a catalogue film once it has `MIN_VOTES`.
pub async fn upcoming_cleanup(
    db: &PgPool,
    today: time::Date,
) -> Result<CleanupReport, ImportError> {
    let mut report = CleanupReport::default();
    for (film, release, last_listed, votes) in store::unlisted_added_films(db).await? {
        match domain::upcoming_cleanup_action(today, release, last_listed, votes) {
            CleanupAction::Wait => {}
            CleanupAction::KeepAsCatalogue => {
                store::stop_tracking(db, film).await?;
                report.kept_as_catalogue += 1;
            }
            CleanupAction::Delete => {
                if store::delete_unused_film(db, film).await? {
                    report.deleted += 1;
                } else {
                    report.in_use += 1;
                }
            }
        }
    }
    if report != CleanupReport::default() {
        tracing::info!(?report, "upcoming films cleaned up");
    }
    Ok(report)
}

/// Clean-up of the film details nobody opens (SR-11, #264; design
/// `docs/superpowers/specs/2026-11-21-catalog-film-api-design.md` §2.3): details fetched when a
/// page was opened and not viewed for [`domain::DETAILS_KEEP_DAYS`] days, or beyond the
/// [`domain::MAX_ON_DEMAND_DETAILS`] most recently viewed ones, lose their texts, cast and
/// providers, and the people left without credits go, [`domain::DETAILS_EVICTION_BATCH`] films per
/// transaction until none is left. The runtime and the directors stay: other areas read them
/// through [`crate::CatalogService::summaries`]. The film stays listed and its page fetches the details again when opened.
pub async fn evict_unviewed_details(db: &PgPool) -> Result<EvictionReport, ImportError> {
    let mut report = EvictionReport::default();
    loop {
        let (details, people) = store::evict_unviewed_details(
            db,
            domain::DETAILS_KEEP_DAYS,
            domain::MAX_ON_DEMAND_DETAILS,
            domain::DETAILS_EVICTION_BATCH,
        )
        .await?;
        report.details += details;
        report.people += people;
        if details < domain::DETAILS_EVICTION_BATCH as u64 {
            break;
        }
    }
    if report != EvictionReport::default() {
        tracing::info!(?report, "unviewed film details trimmed");
    }
    Ok(report)
}

/// The first `top` films of one "Coming Soon" query, most popular first.
async fn upcoming_list(
    tmdb: &TmdbClient,
    region: Option<&str>,
    first_day: time::Date,
    last_day: time::Date,
    top: usize,
) -> Result<Vec<DiscoverFilm>, ImportError> {
    let query = UpcomingQuery {
        region: region.map(str::to_owned),
        from_date: first_day.to_string(),
        to_date: last_day.to_string(),
    };
    let mut films = Vec::new();
    let mut page = 1;
    loop {
        let answer = tmdb.discover_upcoming(&query, page).await?;
        let empty = answer.results.is_empty();
        films.extend(answer.results);
        if films.len() >= top || empty || page >= answer.total_pages.min(domain::MAX_DISCOVER_PAGES)
        {
            break;
        }
        page += 1;
    }
    films.truncate(top);
    Ok(films)
}

/// Refreshes one tracked film from `/movie/{id}`: its film-list row (so the clean-up sees its
/// votes), its details and its Turkish date. Details of a film the sync added are permanent.
/// `None`: `screen` refused the new text, so the film leaves the list and keeps what is stored.
async fn refresh_film(
    db: &PgPool,
    tmdb: &TmdbClient,
    film_id: i64,
    added_by_sync: bool,
    screen: &dyn FilmTextScreen,
) -> Result<Option<u64>, ImportError> {
    let mut movie = tmdb.movie(film_id).await?;
    movie.id = film_id;
    let texts = [&movie.title, &movie.original_title, &movie.overview]
        .map(|text| text.as_deref().unwrap_or_default());
    if !allows(screen, film_id, texts) {
        store::unlist_upcoming_film(db, film_id).await?;
        return Ok(None);
    }
    if let (Some(title), Some(original_title)) = (movie.title.clone(), movie.original_title.clone())
    {
        let row = FilmRow {
            id: film_id,
            title,
            original_title,
            release_date: movie.release_date.as_deref().and_then(domain::date_part),
            poster_path: movie.poster_path.clone(),
            genre_ids: movie.genres.iter().map(|genre| genre.id).collect(),
            popularity: movie.popularity,
            vote_average: movie.vote_average,
            vote_count: movie.vote_count,
        };
        store::upsert_films(db, &[row]).await?;
    }
    let rows = details_rows(movie, added_by_sync);
    Ok(Some(store::save_details(db, &rows).await?))
}

/// Fetches one film's details from TMDB and stores them. Returns the people rows written.
/// The film must already be in the film list.
pub(crate) async fn import_details(
    db: &PgPool,
    tmdb: &TmdbClient,
    film_id: i64,
    permanent: bool,
) -> Result<u64, ImportError> {
    let movie = tmdb.movie(film_id).await?;
    let rows = details_rows(movie, permanent);
    Ok(store::save_details(db, &rows).await?)
}

/// Turns TMDB's answer into the rows of `film_details` and the tables that hang off it,
/// keeping the main cast and key crew only.
fn details_rows(movie: MovieDetails, permanent: bool) -> DetailsRows {
    let mut rows = DetailsRows {
        film_id: movie.id,
        overview: movie.overview.unwrap_or_default(),
        runtime_minutes: movie.runtime,
        original_language: movie.original_language,
        backdrop_path: movie.backdrop_path,
        permanent,
        ..DetailsRows::default()
    };

    for cast in movie.credits.cast {
        if !domain::keeps_cast_credit(cast.order) {
            continue;
        }
        rows.people.push(PersonRow {
            id: cast.id,
            name: cast.name,
            profile_path: cast.profile_path,
            known_for_department: cast.known_for_department,
            popularity: cast.popularity,
        });
        rows.credits.push(CreditRow {
            id: cast.credit_id,
            person_id: cast.id,
            kind: "cast",
            character: cast.character,
            department: None,
            job: None,
            position: cast.order,
        });
    }

    let mut crew_position = 0;
    for crew in movie.credits.crew {
        if !domain::keeps_crew_credit(&crew.job) {
            continue;
        }
        rows.people.push(PersonRow {
            id: crew.id,
            name: crew.name,
            profile_path: crew.profile_path,
            known_for_department: crew.known_for_department,
            popularity: crew.popularity,
        });
        rows.credits.push(CreditRow {
            id: crew.credit_id,
            person_id: crew.id,
            kind: "crew",
            character: None,
            department: Some(crew.department),
            job: Some(crew.job),
            position: crew_position,
        });
        crew_position += 1;
    }

    for (country, groups) in &movie.watch_providers.results {
        if country.len() != 2 || !country.bytes().all(|b| b.is_ascii_uppercase()) {
            continue;
        }
        for (group, providers) in groups.groups() {
            let Some(kind) = ProviderKind::from_tmdb(group) else {
                continue;
            };
            for provider in providers {
                rows.providers.push(ProviderRow {
                    id: provider.provider_id,
                    name: provider.provider_name.clone(),
                    logo_path: provider.logo_path.clone(),
                    display_priority: provider.display_priority,
                });
                rows.film_providers.push(FilmProviderRow {
                    country: country.clone(),
                    kind: kind.as_str(),
                    provider_id: provider.provider_id,
                });
            }
        }
    }

    let turkish: Vec<(String, i16)> = movie
        .release_dates
        .results
        .into_iter()
        .filter(|country| country.iso_3166_1 == "TR")
        .flat_map(|country| country.release_dates)
        .map(|release| (release.release_date, release.kind))
        .collect();
    rows.release_tr = domain::pick_turkish_release(&turkish);

    rows
}
