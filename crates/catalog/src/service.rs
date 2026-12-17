use std::{
    collections::{HashMap, HashSet},
    sync::{Arc, Mutex},
    time::Instant,
};

use kernel::{AppError, DomainEvent, EventBus, FilmId, PersonId};
use sqlx::PgPool;

use crate::{
    TmdbClient,
    domain::{
        self, ActedFilm, CastMember, Director, FilmCard, FilmCards, FilmDetails, FilmPage,
        FilmSummary, Genre, OnDemandFetch, PersonCard, PersonPage, PlatformLink, ProviderOffer,
        ReleaseDate, UpcomingFilm, UpcomingFilms,
    },
    jobs, store,
};

/// Use cases of the catalog area. Other crates reach catalog data only through this type.
#[derive(Clone)]
pub struct CatalogService {
    db: PgPool,
    /// `None`: no TMDB access token, so pages show only what is stored (NFR-21).
    tmdb: Option<TmdbClient>,
    on_demand: OnDemandFetch,
    /// Window of [`domain::take_fetch`], shared by every clone.
    fetches: Arc<Mutex<(Instant, u32)>>,
    /// Where `ReleaseUpcoming` goes; `services/api` passes the shared bus ([`Self::with_events`]).
    events: EventBus,
}

impl CatalogService {
    pub fn new(db: PgPool) -> Self {
        Self {
            db,
            tmdb: None,
            on_demand: OnDemandFetch::default(),
            fetches: Arc::new(Mutex::new((Instant::now(), 0))),
            events: EventBus::default(),
        }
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
        jobs::upcoming_sync(&self.db, tmdb, today).await.map(Some)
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
    /// `None` / empty when the film's details are not stored (FR-05.14).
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
            .map(
                |(
                    id,
                    title,
                    original_title,
                    release_year,
                    poster_path,
                    genres,
                    runtime,
                    ids,
                    names,
                )| {
                    let directors = ids
                        .unwrap_or_default()
                        .into_iter()
                        .zip(names.unwrap_or_default())
                        .map(|(id, name)| Director {
                            id: PersonId(id),
                            name,
                        })
                        .collect();
                    let summary = FilmSummary {
                        id: FilmId(id),
                        title,
                        original_title,
                        release_year,
                        poster_path,
                        genres,
                        runtime_minutes: runtime,
                        directors,
                        // Contract placeholder (BG-CAT-01): the date comes with the logic.
                        release_date: None,
                        turkish_date: false,
                    };
                    (FilmId(id), summary)
                },
            )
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
        let pattern = search.text.as_deref().map(domain::contains_pattern);
        let mut rows = store::search_films(
            &self.db,
            &store::FilmSearchRows {
                text: search.text.as_deref(),
                pattern: pattern.as_deref(),
                genres: &search.genres,
                year_from: search.year_from,
                year_to: search.year_to,
                director: search.director.map(|p| p.0),
                actor: search.actor.map(|p| p.0),
                // One more than a page tells whether another page follows.
                limit: domain::FILMS_PER_PAGE + 1,
                offset: search.offset(),
            },
        )
        .await?;
        let has_more =
            rows.len() as i64 > domain::FILMS_PER_PAGE && search.page < domain::MAX_FILM_PAGE;
        rows.truncate(domain::FILMS_PER_PAGE as usize);
        Ok(FilmCards {
            films: rows.into_iter().map(card).collect(),
            page: search.page,
            has_more,
            // Contract placeholder (BG-CAT-03): the count comes with the logic.
            total: 0,
        })
    }

    /// People whose name matches `text` (FR-05.5), best match first; with `role`, only people
    /// with such a credit (BG-CAT-05).
    pub async fn search_people(
        &self,
        text: &str,
        role: Option<domain::PersonRole>,
    ) -> Result<Vec<PersonCard>, AppError> {
        // Contract placeholder (BG-CAT-05): the role filter comes with the logic.
        let _ = role;
        let text = domain::search_text(text)?
            .ok_or_else(|| AppError::Validation("q is required".to_owned()))?;
        let pattern = domain::contains_pattern(&text);
        let rows = store::search_people(&self.db, &text, &pattern, domain::PEOPLE_RESULTS).await?;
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

    /// Every genre, by name, for the filter menu (FR-05.6).
    pub async fn genres(&self) -> Result<Vec<Genre>, AppError> {
        Ok(store::genres(&self.db)
            .await?
            .into_iter()
            .map(|(id, name)| Genre { id, name })
            .collect())
    }

    /// The film page with "Where to watch" for `country` (FR-05.3, FR-05.7, FR-05.11). Missing
    /// details are fetched from TMDB on the first opening (FR-05.14); when that is not possible
    /// right now the page has `details: None` instead of an error (NFR-21).
    pub async fn film_page(
        &self,
        film: FilmId,
        country: Option<&str>,
    ) -> Result<FilmPage, AppError> {
        let country = domain::country(country)?;
        let (exists, has_details) = store::film_state(&self.db, film.0).await?;
        if !exists {
            return Err(AppError::NotFound);
        }
        if !has_details {
            // On failure the page is shown without details (NFR-21).
            self.fetch_film_details(film).await;
        }

        let summary = self
            .summaries(&[film])
            .await?
            .remove(&film)
            .ok_or(AppError::NotFound)?;
        let details = match store::film_details(&self.db, film.0).await? {
            Some((overview, backdrop_path)) => {
                store::touch_film_view(&self.db, film.0).await?;
                let cast = store::film_cast(&self.db, film.0, i64::from(domain::MAIN_CAST_SIZE))
                    .await?
                    .into_iter()
                    .map(|(id, name, character, profile_path)| CastMember {
                        id: PersonId(id),
                        name,
                        character,
                        profile_path,
                    })
                    .collect();
                let providers = store::film_providers(&self.db, film.0, &country).await?;
                Some(FilmDetails {
                    overview,
                    backdrop_path,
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
    /// the page is opened; until then they are empty.
    pub async fn person_page(&self, person: PersonId) -> Result<PersonPage, AppError> {
        let Some(mut row) = store::person(&self.db, person.0).await? else {
            return Err(AppError::NotFound);
        };
        if !row.6 && self.fetch_person_details(person).await {
            row = store::person(&self.db, person.0)
                .await?
                .ok_or(AppError::NotFound)?;
        }
        let (id, name, biography, profile_path, birthday, deathday, _) = row;

        let directed = store::person_directed(&self.db, person.0)
            .await?
            .into_iter()
            .map(card)
            .collect();
        let acted = store::person_acted(&self.db, person.0)
            .await?
            .into_iter()
            .map(
                |(id, title, original_title, year, poster, genres, character)| ActedFilm {
                    film: card((id, title, original_title, year, poster, genres)),
                    character,
                },
            )
            .collect();
        Ok(PersonPage {
            id: PersonId(id),
            name,
            biography,
            profile_path,
            birthday,
            deathday,
            // Contract placeholder (BG-CAT-06): the column comes with the logic.
            known_for_department: None,
            directed,
            acted,
        })
    }

    /// Whether an on-demand TMDB fetch may start now: a TMDB client is configured and the
    /// shared per-minute budget is not used up.
    fn may_fetch(&self) -> bool {
        if self.tmdb.is_none() {
            return false;
        }
        let Ok(mut window) = self.fetches.lock() else {
            return false;
        };
        let (next, allowed) =
            domain::take_fetch(*window, Instant::now(), self.on_demand.per_minute);
        *window = next;
        allowed
    }

    /// Fetches and stores a film's details as non-permanent. `true` when they are stored now.
    async fn fetch_film_details(&self, film: FilmId) -> bool {
        let (Some(tmdb), true) = (&self.tmdb, self.may_fetch()) else {
            return false;
        };
        let fetch = jobs::import_details(&self.db, tmdb, film.0, false);
        match tokio::time::timeout(self.on_demand.timeout, fetch).await {
            Ok(Ok(_)) => true,
            Ok(Err(error)) => {
                tracing::warn!(film = film.0, %error, "film details could not be fetched");
                false
            }
            Err(_) => {
                tracing::warn!(film = film.0, "film details fetch timed out");
                false
            }
        }
    }

    /// Fetches and stores a person's biography and dates. `true` when they are stored now.
    async fn fetch_person_details(&self, person: PersonId) -> bool {
        let (Some(tmdb), true) = (&self.tmdb, self.may_fetch()) else {
            return false;
        };
        let fetch = async {
            let details = tmdb.person(person.0).await?;
            let birthday = details.birthday.as_deref().and_then(domain::date_part);
            let deathday = details.deathday.as_deref().and_then(domain::date_part);
            store::save_person_details(
                &self.db,
                person.0,
                details.biography.as_deref().unwrap_or_default(),
                birthday.as_deref(),
                deathday.as_deref(),
            )
            .await?;
            Ok::<(), jobs::ImportError>(())
        };
        match tokio::time::timeout(self.on_demand.timeout, fetch).await {
            Ok(Ok(())) => true,
            Ok(Err(error)) => {
                tracing::warn!(person = person.0, %error, "person details could not be fetched");
                false
            }
            Err(_) => {
                tracing::warn!(person = person.0, "person details fetch timed out");
                false
            }
        }
    }
}

fn card(
    (id, title, original_title, release_year, poster_path, genres): store::CardRow,
) -> FilmCard {
    FilmCard {
        id: FilmId(id),
        title,
        original_title,
        release_year,
        poster_path,
        genres,
        // Contract placeholder (BG-CAT-02): the directors come with the logic.
        directors: Vec::new(),
    }
}
