use std::collections::HashMap;

use async_trait::async_trait;
use kernel::{AppError, UserId};
use sqlx::PgPool;

use crate::Ratings;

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
    #[expect(dead_code, reason = "read by the first use case (WBS-9.1)")]
    db: PgPool,
}

impl RecommenderService {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }
}
