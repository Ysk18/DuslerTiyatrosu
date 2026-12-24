use std::{
    collections::{HashMap, HashSet},
    sync::{Arc, Mutex},
    time::Instant,
};

use kernel::{AppError, DomainEvent, EventBus, FilmId, PersonId};
use sqlx::PgPool;
use tokio::sync::Semaphore;

use crate::{
    TmdbClient,
    domain::{
        self, ActedFilm, CastMember, Director, FetchClient, FetchWindow, FilmCard, FilmCards,
        FilmDetails, FilmPage, FilmSummary, Genre, OnDemandFetch, PersonCard, PersonPage,
        PlatformLink, ProviderOffer, ReleaseDate, UpcomingFilm, UpcomingFilms, UpcomingRelease,
    },
    jobs,
    screen::{AnyText, FilmTextScreen},
    store,
};

/// Use cases of the catalog area. Other crates reach catalog data only through this type.
#[derive(Clone)]
pub struct CatalogService {
    db: PgPool,
    /// `None`: no TMDB access token, so pages show only what is stored (NFR-21).
    tmdb: Option<TmdbClient>,
    on_demand: OnDemandFetch,
    /// The fetches started this minute, shared by every clone.
    fetches: Arc<Mutex<FetchWindow>>,
    /// Places for the searches that run at once ([`Self::search`]), shared by every clone.
    searches: Arc<Semaphore>,
    /// Where `ReleaseUpcoming` goes; `services/api` passes the shared bus ([`Self::with_events`]).
    events: EventBus,
    /// Checks the text of upcoming films ([`Self::with_text_screen`]).
    screen: Arc<dyn FilmTextScreen>,
}

impl CatalogService {
    pub fn new(db: PgPool) -> Self {
        Self {
            db,
            tmdb: None,
            on_demand: OnDemandFetch::default(),
            fetches: Arc::new(Mutex::new(FetchWindow::new(Instant::now()))),
            searches: Arc::new(Semaphore::new(domain::MAX_CONCURRENT_SEARCHES)),
            events: EventBus::default(),
            screen: Arc::new(AnyText),
        }
    }

    /// Keeps films whose text `screen` refuses off "Coming Soon" (SEC-CAT-06); `services/api`
    /// passes moderation's filter. Without it nothing is refused.
    pub fn with_text_screen(mut self, screen: Arc<dyn FilmTextScreen>) -> Self {
        self.screen = screen;
        self
    }

    /// Publishes catalog's events (`ReleaseUpcoming`) on `events`, the bus other areas listen
    /// to. Without it they go to a bus nobody listens to.
    pub fn with_events(mut self, events: EventBus) -> Self {
        self.events = events;
        self
    }

    /// Release reminders (FR-06.7, FR-06.8; design §6): records and announces, with one
    /// `ReleaseUpcoming` each, the films released on `today` (Turkish date, else primary date)
    /// that were not announced before, and returns them. Run every hour; a second run the same
    /// day announces nothing. Who has the film on a watchlist and the reminder itself belong to
    /// profile and notification. The events go out after the reminders are stored; one lost
    /// with the in-memory bus is not sent again (SEC-CAT-05).
    pub async fn publish_release_reminders(
        &self,
        today: time::Date,
    ) -> Result<Vec<FilmId>, AppError> {
        let mut films = store::claim_release_reminders(&self.db, today).await?;
        films.sort_unstable();
        for film in &films {
            self.events.publish(DomainEvent::ReleaseUpcoming {
                film: FilmId(*film),
            });
        }
        Ok(films.into_iter().map(FilmId).collect())
    }

    /// Lets the film and person pages fetch missing details from TMDB when they are opened
    /// (FR-05.14), within `on_demand`'s timeout and rate.
    pub fn with_tmdb(mut self, tmdb: TmdbClient, on_demand: OnDemandFetch) -> Self {
        self.tmdb = Some(tmdb);
        self.on_demand = on_demand;
        self
    }

    /// "Coming Soon" (FR-06.2–FR-06.5, design §7): tonight's list from `today` on, nearest
    /// first, 20 per page, optionally of one genre. `today` is the date in Istanbul
    /// ([`jobs::today_in_istanbul`]): a film is listed on its release day and gone the next.
    pub async fn upcoming(
        &self,
        query: &[(String, String)],
        today: time::Date,
    ) -> Result<UpcomingFilms, AppError> {
        let request = domain::upcoming_request(query)?;
        // One more than a page tells whether another page follows.
        let mut rows = store::upcoming_films(
            &self.db,
            today,
            request.genre,
            domain::FILMS_PER_PAGE + 1,
            request.offset(),
        )
        .await?;
        let has_more =
            rows.len() as i64 > domain::FILMS_PER_PAGE && request.page < domain::MAX_FILM_PAGE;
        rows.truncate(domain::FILMS_PER_PAGE as usize);
        Ok(UpcomingFilms {
            films: rows
                .into_iter()
                .map(
                    |(id, title, original_title, poster_path, genres, release_date, turkish)| {
                        UpcomingFilm {
                            id: FilmId(id),
                            title,
                            original_title,
                            poster_path,
                            genres,
                            release_date,
                            turkish_date: turkish,
                        }
                    },
                )
                .collect(),
            page: request.page,
            has_more,
        })
    }

    /// The genres that "Coming Soon" has films for on `today`, by name: its genre chips (FR-06.4).
    pub async fn upcoming_genres(&self, today: time::Date) -> Result<Vec<Genre>, AppError> {
        Ok(store::upcoming_genres(&self.db, today)
            .await?
            .into_iter()
            .map(|(id, name)| Genre { id, name })
            .collect())
    }

    /// Runs the upcoming sync (WBS-6.1, [`jobs::upcoming_sync`]) when TMDB is configured and
    /// no run succeeded in the last [`domain::UPCOMING_SYNC_EVERY_HOURS`] hours. Checked every
    /// hour, so a run missed by a restart or a TMDB outage is retried within the hour. `today`
    /// is the date in Istanbul ([`jobs::today_in_istanbul`]). `None`: nothing to do.
    pub async fn sync_upcoming_if_due(
        &self,
        today: time::Date,
    ) -> Result<Option<jobs::UpcomingReport>, jobs::ImportError> {
        let Some(tmdb) = &self.tmdb else {
            return Ok(None);
        };
        if store::upcoming_synced_within(&self.db, domain::UPCOMING_SYNC_EVERY_HOURS).await? {
            return Ok(None);
        }
        jobs::upcoming_sync(&self.db, tmdb, today, self.screen.as_ref())
            .await
            .map(Some)
    }

    /// Trims the film details nobody opened for [`domain::DETAILS_KEEP_DAYS`] days and those
    /// over [`domain::MAX_ON_DEMAND_DETAILS`] ([`jobs::evict_unviewed_details`], SR-11). `services/api` runs it every hour.
    pub async fn evict_unviewed_details(&self) -> Result<jobs::EvictionReport, jobs::ImportError> {
        jobs::evict_unviewed_details(&self.db).await
    }

    /// The most popular released films, most popular first: the list recommendations fall back
    /// to when they cannot be computed (FR-10.4, NFR-22, R-05). Only films with at least
    /// [`domain::POPULAR_MIN_VOTES`] votes and an average of [`domain::POPULAR_MIN_AVERAGE`]
    /// are included. `limit` is kept between 1 and [`domain::POPULAR_MAX_LIMIT`].
    pub async fn popular(&self, limit: u32) -> Result<Vec<FilmId>, AppError> {
        let ids = store::popular_film_ids(
            &self.db,
            domain::popular_limit(limit),
            domain::POPULAR_MIN_VOTES,
            domain::POPULAR_MIN_AVERAGE,
        )
        .await?;
        Ok(ids.into_iter().map(FilmId).collect())
    }

    /// Summaries of `films` in one lookup (FR-05.12): what other areas use instead of reading
    /// the `catalog` tables, for example profile's yearly statistics (FR-08.8). Films that are
    /// not in the catalogue are left out; repeated ids give one entry. Runtime and directors are
    /// `None` / empty when the film's details were never stored (FR-05.14); the clean-up of
    /// details nobody opens keeps both.
    pub async fn summaries(
        &self,
        films: &[FilmId],
    ) -> Result<HashMap<FilmId, FilmSummary>, AppError> {
        let mut seen = HashSet::new();
        let ids: Vec<i64> = films
            .iter()
            .map(|film| film.0)
            .filter(|id| seen.insert(*id))
            .collect();
        if ids.is_empty() {
            return Ok(HashMap::new());
        }

        let rows = store::film_summaries(&self.db, &ids).await?;
        Ok(rows
            .into_iter()
            .map(|row| {
                let directors = row
                    .director_ids
                    .unwrap_or_default()
                    .into_iter()
                    .zip(row.director_names.unwrap_or_default())
                    .map(|(id, name)| Director {
                        id: PersonId(id),
                        name,
                    })
                    .collect();
                // The one release-date rule of Coming Soon and profile (BG-CAT-01, BG-CAT-12).
                let release = domain::release_date(row.turkish_date, row.primary_date);
                let summary = FilmSummary {
                    id: FilmId(row.id),
                    title: row.title,
                    original_title: row.original_title,
                    release_year: row.release_year,
                    poster_path: row.poster_path,
                    genres: row.genres,
                    runtime_minutes: row.runtime_minutes,
                    directors,
                    release_date: release.map(|release| release.date),
                    turkish_date: release.is_some_and(|release| release.turkish),
                };
                (FilmId(row.id), summary)
            })
            .collect())
    }

    /// Release dates of `films` in one query (BG-CAT-12). Films with neither date, and ids not
    /// in the catalogue, are left out; repeated ids give one entry. Not a page view. At most 1000
    /// ids per call (`Validation` above; callers pass one page or one watchlist, which is
    /// bounded).
    pub async fn release_dates(
        &self,
        films: &[FilmId],
    ) -> Result<HashMap<FilmId, ReleaseDate>, AppError> {
        let ids = domain::batch_ids(films)?;
        if ids.is_empty() {
            return Ok(HashMap::new());
        }
        Ok(store::release_dates(&self.db, &ids)
            .await?
            .into_iter()
            .filter_map(|(id, turkish, primary)| {
                Some((FilmId(id), domain::release_date(turkish, primary)?))
            })
            .collect())
    }

    /// "Where to watch" of many films in one country, as the film page shows it (BG-CAT-13;
    /// BG-CAT-08: one entry per platform, `Platform::ALL` order, with kinds and logo). `country`:
    /// an ISO 3166-1 code; `None` = the catalogue default (`TR`). Films with nothing to show in
    /// that country (no stored details, no providers, or none of our platforms) are left out.
    /// Never fetches from TMDB. At most 1000 films (`Validation` above; a Movie Night page names
    /// at most 220).
    pub async fn platform_links(
        &self,
        films: &[FilmId],
        country: Option<&str>,
    ) -> Result<HashMap<FilmId, Vec<PlatformLink>>, AppError> {
        let country = domain::country(country)?;
        let ids = domain::batch_ids(films)?;
        if ids.is_empty() {
            return Ok(HashMap::new());
        }
        let mut films: HashMap<i64, (String, Vec<ProviderOffer>)> = HashMap::new();
        for (id, title, offer) in store::films_providers(&self.db, &ids, &country).await? {
            let (_, offers) = films.entry(id).or_insert_with(|| (title, Vec::new()));
            offers.push(offer);
        }
        Ok(films
            .into_iter()
            .map(|(id, (title, offers))| (FilmId(id), domain::platform_links(&offers, &title)))
            .filter(|(_, links)| !links.is_empty())
            .collect())
    }

    /// One page of films matching a search and filters (FR-05.5, FR-05.6). `query` is the
    /// request's query pairs; see [`domain::film_search`].
    pub async fn search_films(&self, query: &[(String, String)]) -> Result<FilmCards, AppError> {
        let search = domain::film_search(query)?;
        let patterns = search.text.as_deref().map(domain::search_patterns);
        let (page, offset) = (search.page, search.offset());
        let any_genre = search.genre_match == domain::GenreMatch::Any;
        // The page and the total of every page (BG-CAT-03). They hold one search place, so they
        // run one after the other: a search never uses more than one connection (SR-26).
        let db = self.db.clone();
        let (mut rows, total) = self
            .search(async move {
                let rows = film_search_rows(&search, patterns.as_ref(), any_genre, offset);
                let films = store::search_films(&db, &rows).await?;
                let total = store::count_films(&db, &rows).await?;
                Ok((films, total))
            })
            .await?;
        let has_more = rows.len() as i64 > domain::FILMS_PER_PAGE && page < domain::MAX_FILM_PAGE;
        rows.truncate(domain::FILMS_PER_PAGE as usize);
        Ok(FilmCards {
            films: rows.into_iter().map(card).collect(),
            page,
            has_more,
            total: u64::try_from(total).unwrap_or_default(),
        })
    }

    /// People whose name matches `text` (FR-05.5), best match first; with `role`, only people
    /// with such a credit, so each one has films to filter by (BG-CAT-05).
    pub async fn search_people(
        &self,
        text: &str,
        role: Option<domain::PersonRole>,
    ) -> Result<Vec<PersonCard>, AppError> {
        let text = domain::search_text(text)?
            .ok_or_else(|| AppError::Validation("q is required".to_owned()))?;
        let patterns = domain::search_patterns(&text);
        let db = self.db.clone();
        let rows = self
            .search(async move {
                store::search_people(&db, &text, &patterns, role, domain::PEOPLE_RESULTS).await
            })
            .await?;
        Ok(rows
            .into_iter()
            .map(
                |(id, name, profile_path, known_for_department)| PersonCard {
                    id: PersonId(id),
                    name,
                    profile_path,
                    known_for_department,
                },
            )
            .collect())
    }

    /// Runs a search query when one of the [`domain::MAX_CONCURRENT_SEARCHES`] places is free, or
    /// refuses it after [`domain::SEARCH_WAIT`] (SR-26). The query runs in its own task, which
    /// holds the place: when the caller goes away, PostgreSQL still finishes the query and the
    /// connection stays busy, so the place must stay taken too.
    async fn search<T: Send + 'static>(
        &self,
        query: impl Future<Output = sqlx::Result<T>> + Send + 'static,
    ) -> Result<T, AppError> {
        let place = Arc::clone(&self.searches).acquire_owned();
        let Ok(Ok(place)) = tokio::time::timeout(domain::SEARCH_WAIT, place).await else {
            tracing::warn!("search refused: every place is taken");
            return Err(AppError::RateLimited {
                retry_after_secs: domain::SEARCH_WAIT.as_secs(),
            });
        };
        let task = tokio::spawn(async move {
            let rows = query.await;
            drop(place);
            rows
        });
        Ok(task
            .await
            .map_err(|error| AppError::Internal(Box::new(error)))??)
    }

    /// Every genre, by name, for the filter menu (FR-05.6).
    pub async fn genres(&self) -> Result<Vec<Genre>, AppError> {
        Ok(store::genres(&self.db)
            .await?
            .into_iter()
            .map(|(id, name)| Genre { id, name })
            .collect())
    }

    /// The release of `film` that is still ahead on `today`; `None` when it is out, has no known
    /// date or is not in the catalogue. Profile asks before a log or a rating.
    pub async fn upcoming_release(
        &self,
        film: FilmId,
        today: time::Date,
    ) -> Result<Option<UpcomingRelease>, AppError> {
        let dates = store::film_release_dates(&self.db, film.0).await?;
        Ok(dates.and_then(|(turkish, primary)| domain::upcoming_release(today, turkish, primary)))
    }

    /// The film page with "Where to watch" for `country` (FR-05.3, FR-05.7, FR-05.11). Missing
    /// details are fetched from TMDB on the first opening (FR-05.14); when that is not possible
    /// right now the page has `details: None` instead of an error (NFR-21), and a fetch that
    /// failed is not repeated for a while ([`jobs::ImportError::retry_minutes`], SR-11).
    /// `client` is who opens it: each has a share of the fetches (SEC-CAT-01).
    pub async fn film_page(
        &self,
        film: FilmId,
        country: Option<&str>,
        client: &FetchClient,
    ) -> Result<FilmPage, AppError> {
        let country = domain::country(country)?;
        let needs_details = store::film_needs_details(&self.db, film.0)
            .await?
            .ok_or(AppError::NotFound)?;
        if needs_details {
            // On failure the page is shown without details (NFR-21).
            self.fetch_film_details(film, client).await;
        }

        let summary = self
            .summaries(&[film])
            .await?
            .remove(&film)
            .ok_or(AppError::NotFound)?;
        let details = match store::film_details(&self.db, film.0).await? {
            Some((overview, backdrop_path)) => {
                store::touch_film_view(&self.db, film.0).await?;
                let member = |(id, name, character, profile_path): store::CastRow| CastMember {
                    id: PersonId(id),
                    name,
                    character,
                    profile_path,
                };
                let cast = store::film_cast(&self.db, film.0, i64::from(domain::MAIN_CAST_SIZE))
                    .await?
                    .into_iter()
                    .map(member)
                    .collect();
                let directors = store::film_directors(&self.db, film.0)
                    .await?
                    .into_iter()
                    .map(member)
                    .collect();
                let providers = store::film_providers(&self.db, film.0, &country).await?;
                Some(FilmDetails {
                    overview,
                    backdrop_path,
                    directors,
                    cast,
                    platforms: domain::platform_links(&providers, &summary.title),
                })
            }
            None => None,
        };
        Ok(FilmPage {
            film: summary,
            details,
        })
    }

    /// The person page (FR-05.4). The biography and dates are fetched from TMDB the first time
    /// the page is opened, within the same limits as [`Self::film_page`]; until then they are
    /// empty.
    pub async fn person_page(
        &self,
        person: PersonId,
        client: &FetchClient,
    ) -> Result<PersonPage, AppError> {
        let Some(mut row) = store::person(&self.db, person.0).await? else {
            return Err(AppError::NotFound);
        };
        // Biography and filmography together; the filmography is refetched after 30 days, and a
        // failed fetch is not repeated before its wait is over (SR-11).
        if !(row.details_fetched && row.filmography_fresh)
            && row.retry_due
            && self.fetch_person_details(person, client).await
        {
            row = store::person(&self.db, person.0)
                .await?
                .ok_or(AppError::NotFound)?;
        }

        let directed = store::person_directed(&self.db, person.0)
            .await?
            .into_iter()
            .map(card)
            .collect();
        let acted = store::person_acted(&self.db, person.0)
            .await?
            .into_iter()
            .map(|row| ActedFilm {
                film: card(row.card),
                character: row.character,
            })
            .collect();
        Ok(PersonPage {
            id: PersonId(row.id),
            name: row.name,
            biography: row.biography,
            profile_path: row.profile_path,
            birthday: row.birthday,
            deathday: row.deathday,
            known_for_department: row.known_for_department,
            directed,
            acted,
        })
    }

    /// Whether an on-demand TMDB fetch may start now for `client`: a TMDB client is configured
    /// and neither the shared per-minute budget nor this client's share is used up.
    fn may_fetch(&self, client: &FetchClient) -> bool {
        if self.tmdb.is_none() {
            return false;
        }
        let Ok(mut window) = self.fetches.lock() else {
            return false;
        };
        window.take(client, Instant::now(), &self.on_demand)
    }

    /// Fetches and stores a film's details as non-permanent. `true` when they are stored now.
    async fn fetch_film_details(&self, film: FilmId, client: &FetchClient) -> bool {
        let (Some(tmdb), true) = (&self.tmdb, self.may_fetch(client)) else {
            return false;
        };
        let fetch = jobs::import_details(&self.db, tmdb, film.0, false);
        let wait = match tokio::time::timeout(self.on_demand.timeout, fetch).await {
            Ok(Ok(_)) => return true,
            Ok(Err(error)) => {
                tracing::warn!(film = film.0, %error, "film details could not be fetched");
                error.retry_minutes()
            }
            Err(_) => {
                tracing::warn!(film = film.0, "film details fetch timed out");
                domain::RETRY_FAILED_FETCH_MINUTES
            }
        };
        if let Err(error) = store::film_retry_after(&self.db, film.0, wait).await {
            tracing::error!(film = film.0, %error, "failed fetch not recorded");
        }
        false
    }

    /// Fetches and stores a person's biography and dates. `true` when they are stored now.
    async fn fetch_person_details(&self, person: PersonId, client: &FetchClient) -> bool {
        let (Some(tmdb), true) = (&self.tmdb, self.may_fetch(client)) else {
            return false;
        };
        let fetch = async {
            let details = tmdb.person(person.0).await?;
            let birthday = details.birthday.as_deref().and_then(domain::date_part);
            let deathday = details.deathday.as_deref().and_then(domain::date_part);
            let credits = details.movie_credits;
            let films: Vec<store::PersonFilm> = credits
                .cast
                .into_iter()
                .map(|cast| store::PersonFilm {
                    film_id: cast.id,
                    role: "cast",
                    character: cast.character,
                })
                .chain(
                    credits
                        .crew
                        .into_iter()
                        .filter(|crew| crew.job == "Director")
                        .map(|crew| store::PersonFilm {
                            film_id: crew.id,
                            role: "director",
                            character: None,
                        }),
                )
                .collect();
            store::save_person_page(
                &self.db,
                person.0,
                details.biography.as_deref().unwrap_or_default(),
                birthday.as_deref(),
                deathday.as_deref(),
                &films,
            )
            .await?;
            Ok::<(), jobs::ImportError>(())
        };
        let wait = match tokio::time::timeout(self.on_demand.timeout, fetch).await {
            Ok(Ok(())) => return true,
            Ok(Err(error)) => {
                tracing::warn!(person = person.0, %error, "person details could not be fetched");
                error.retry_minutes()
            }
            Err(_) => {
                tracing::warn!(person = person.0, "person details fetch timed out");
                domain::RETRY_FAILED_FETCH_MINUTES
            }
        };
        if let Err(error) = store::person_retry_after(&self.db, person.0, wait).await {
            tracing::error!(person = person.0, %error, "failed fetch not recorded");
        }
        false
    }
}

/// The bound filters of `search`; `patterns` is `domain::search_patterns` of its text.
fn film_search_rows<'a>(
    search: &'a domain::FilmSearch,
    patterns: Option<&'a [String; 2]>,
    any_genre: bool,
    offset: i64,
) -> store::FilmSearchRows<'a> {
    store::FilmSearchRows {
        text: search.text.as_deref(),
        patterns,
        genres: &search.genres,
        year_from: search.year_from,
        year_to: search.year_to,
        director: search.director.map(|p| p.0),
        actor: search.actor.map(|p| p.0),
        any_genre,
        sort: search.sort,
        // One more than a page tells whether another page follows.
        limit: domain::FILMS_PER_PAGE + 1,
        offset,
    }
}

fn card(row: store::CardRow) -> FilmCard {
    FilmCard {
        id: FilmId(row.id),
        title: row.title,
        original_title: row.original_title,
        release_year: row.release_year,
        poster_path: row.poster_path,
        genres: row.genres,
        directors: row
            .director_ids
            .into_iter()
            .zip(row.director_names)
            .map(|(id, name)| Director {
                id: PersonId(id),
                name,
            })
            .collect(),
    }
}
