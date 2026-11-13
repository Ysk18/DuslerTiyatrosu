use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use kernel::{AppError, EventBus, UserId};
use sqlx::PgPool;

use crate::Ratings;

mod matches;

pub use matches::MatchRequestOutcome;

/// Where the recompute job reads every user's ratings from.
///
/// Ratings belong to `profile` (WBS-8.1); until its ratings table exists the job cannot read real
/// data. `services/api` will wire an adapter over profile's service; tests and the demo use the
/// `HashMap` implementation.
#[async_trait]
pub trait RatingsSource: Send + Sync {
    /// Ratings (0.5–5 stars) of every user who rated at least one film.
    async fn all_ratings(&self) -> Result<HashMap<UserId, Ratings>, AppError>;
}

#[async_trait]
impl RatingsSource for HashMap<UserId, Ratings> {
    async fn all_ratings(&self) -> Result<HashMap<UserId, Ratings>, AppError> {
        Ok(self.clone())
    }
}

/// Use cases of the recommender area. Other crates reach recommender data only through this type.
#[derive(Clone)]
pub struct RecommenderService {
    pub(crate) db: PgPool,
    pub(crate) events: EventBus,
    pub(crate) ratings: Arc<dyn RatingsSource>,
}

impl RecommenderService {
    pub fn new(db: PgPool, events: EventBus, ratings: Arc<dyn RatingsSource>) -> Self {
        Self {
            db,
            events,
            ratings,
        }
    }
}
