//! Moderation's part of the admin statistics (FR-04.7, ADR 0026).

use async_trait::async_trait;
use identity::{PlatformCount, StatsSource};
use kernel::AppError;
use sqlx::PgPool;

use crate::store;

/// Reports for `identity::AdminService`. Holds only the pool, so no reference cycle with
/// identity.
#[derive(Clone)]
pub struct ModerationCounts {
    db: PgPool,
}

impl ModerationCounts {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }
}

#[async_trait]
impl StatsSource for ModerationCounts {
    async fn counts(&self) -> Result<Vec<(PlatformCount, u64)>, AppError> {
        let mut conn = self.db.acquire().await?;
        let reports = store::count_reports(&mut conn).await?;
        Ok(vec![(
            PlatformCount::Reports,
            u64::try_from(reports).unwrap_or_default(),
        )])
    }
}
