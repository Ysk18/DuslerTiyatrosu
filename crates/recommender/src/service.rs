use std::collections::{HashMap, HashSet};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, RwLock};

use async_trait::async_trait;
use kernel::{AppError, EventBus, FilmId, UserId};
use sqlx::PgPool;

use crate::Ratings;

mod engine;
mod matches;
mod recommendations;

pub use crate::domain::recommend::GroupScore;
pub(crate) use engine::Engine;
pub use matches::{MatchLookup, MatchRequestOutcome};
pub use recommendations::{FallbackReason, RecommendationSource, Recommendations};

/// Where the recommender reads ratings from.
///
/// Ratings belong to `profile` (WBS-8.1); until its ratings table exists the job cannot read real
/// data. `services/api` will wire an adapter over profile's service; tests and the demo use the
/// `HashMap` implementation.
#[async_trait]
pub trait RatingsSource: Send + Sync {
    /// Ratings (0.5–5 stars) of every user who rated at least one film. Read for a refit.
    async fn all_ratings(&self) -> Result<HashMap<UserId, Ratings>, AppError>;

    /// Current ratings of `users`; a user without ratings is left out. Read for a fold-in, so it
    /// must not read every user's ratings.
    async fn ratings_of(&self, users: &[UserId]) -> Result<HashMap<UserId, Ratings>, AppError>;

    /// Films each of `users` watched: rated or logged in the diary (D10). Recommendations leave
    /// them out.
    ///
    /// The default counts the rated films only (for sources without a diary, such as tests).
    /// `ProfileRatingsSource` in `services/api` overrides it with the diary's films.
    async fn watched_films(
        &self,
        users: &[UserId],
    ) -> Result<HashMap<UserId, HashSet<FilmId>>, AppError> {
        Ok(self
            .ratings_of(users)
            .await?
            .into_iter()
            .map(|(user, ratings)| (user, ratings.into_keys().collect()))
            .collect())
    }
}

/// Where the popular films of the fallback come from (FR-10.4, D8): `catalog`'s list by TMDB
/// popularity, most popular first. Tests use a fixed `Vec<FilmId>`.
#[async_trait]
pub trait PopularFilms: Send + Sync {
    /// At most `limit` popular film ids, most popular first.
    async fn popular(&self, limit: u32) -> Result<Vec<FilmId>, AppError>;
}

#[async_trait]
impl PopularFilms for catalog::CatalogService {
    async fn popular(&self, limit: u32) -> Result<Vec<FilmId>, AppError> {
        catalog::CatalogService::popular(self, limit).await
    }
}

#[async_trait]
impl PopularFilms for Vec<FilmId> {
    async fn popular(&self, limit: u32) -> Result<Vec<FilmId>, AppError> {
        Ok(self.iter().copied().take(limit as usize).collect())
    }
}

#[async_trait]
impl RatingsSource for HashMap<UserId, Ratings> {
    async fn all_ratings(&self) -> Result<HashMap<UserId, Ratings>, AppError> {
        Ok(self.clone())
    }

    async fn ratings_of(&self, users: &[UserId]) -> Result<HashMap<UserId, Ratings>, AppError> {
        Ok(users
            .iter()
            .filter_map(|user| Some((*user, self.get(user)?.clone())))
            .collect())
    }
}

/// Use cases of the recommender area. Other crates reach recommender data only through this type.
///
/// Clones share the taste model in memory.
#[derive(Clone)]
pub struct RecommenderService {
    pub(crate) db: PgPool,
    pub(crate) events: EventBus,
    pub(crate) ratings: Arc<dyn RatingsSource>,
    /// Popular films for the fallback; no films until [`Self::with_popular`] sets a source.
    pub(crate) popular: Arc<dyn PopularFilms>,
    /// The current taste model and twin index; `None` until loaded or fitted. Never held across
    /// an `.await`.
    pub(crate) engine: Arc<RwLock<Option<Engine>>>,
    /// Set when the event channel dropped events (fix B); the next job run takes it.
    pub(crate) events_missed: Arc<AtomicBool>,
}

impl RecommenderService {
    pub fn new(db: PgPool, events: EventBus, ratings: Arc<dyn RatingsSource>) -> Self {
        Self {
            db,
            events,
            ratings,
            popular: Arc::new(Vec::<FilmId>::new()),
            engine: Arc::default(),
            events_missed: Arc::default(),
        }
    }

    /// Sets where the popular films of the fallback come from (`catalog` in `services/api`).
    pub fn with_popular(mut self, popular: Arc<dyn PopularFilms>) -> Self {
        self.popular = popular;
        self
    }
}
