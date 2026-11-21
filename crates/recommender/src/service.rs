use std::collections::HashMap;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, RwLock};

use async_trait::async_trait;
use kernel::{AppError, EventBus, UserId};
use sqlx::PgPool;

use crate::Ratings;

mod engine;
mod matches;

pub(crate) use engine::Engine;
pub use matches::MatchRequestOutcome;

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
            engine: Arc::default(),
            events_missed: Arc::default(),
        }
    }
}
