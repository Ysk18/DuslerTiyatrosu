//! Profile's part of the admin statistics (FR-04.7, ADR 0026).

use async_trait::async_trait;
use identity::{PlatformCount, StatsSource};
use kernel::AppError;
use sqlx::PgPool;

use crate::store;

/// Logged films and reviews for `identity::AdminService`. Holds only the pool, so no reference
/// cycle with identity.
#[derive(Clone)]
pub struct ProfileCounts {
    db: PgPool,
}

impl ProfileCounts {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }
}

#[async_trait]
impl StatsSource for ProfileCounts {
    async fn counts(&self) -> Result<Vec<(PlatformCount, u64)>, AppError> {
        let (logged, reviews) = store::platform_counts(&self.db).await?;
        Ok(vec![
            (
                PlatformCount::LoggedFilms,
                u64::try_from(logged).unwrap_or_default(),
            ),
            (
                PlatformCount::Reviews,
                u64::try_from(reviews).unwrap_or_default(),
            ),
        ])
    }
}
