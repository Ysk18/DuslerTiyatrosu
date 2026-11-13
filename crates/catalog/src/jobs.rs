//! Background jobs of the catalog area. `services/api` runs or schedules them.

use std::{
    collections::HashSet,
    time::{SystemTime, UNIX_EPOCH},
};

use futures::{StreamExt, stream};
use sqlx::PgPool;

use crate::{
    domain::{self, ProviderKind, ReleaseSlice},
    store::{self, CreditRow, DetailsRows, FilmProviderRow, FilmRow, PersonRow, ProviderRow},
    tmdb::{DiscoverQuery, MovieDetails, TmdbClient, TmdbError},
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
    films: Vec<crate::tmdb::DiscoverFilm>,
    on_film: &mut (dyn FnMut(i64) + Send),
) -> Result<u64, ImportError> {
    let rows: Vec<FilmRow> = films
        .into_iter()
        .map(|film| {
            on_film(film.id);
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
        })
        .collect();
    Ok(store::upsert_films(db, &rows).await?)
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
