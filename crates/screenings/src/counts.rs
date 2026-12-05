//! Screenings' part of the admin statistics (FR-04.7, ADR 0026).

use async_trait::async_trait;
use identity::{PlatformCount, StatsSource};
use kernel::AppError;
use sqlx::PgPool;

use crate::store;

/// Movie Nights and Film Events for `identity::AdminService`. Holds only the pool, so no
/// reference cycle with identity.
#[derive(Clone)]
pub struct ScreeningsCounts {
    db: PgPool,
}

impl ScreeningsCounts {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }
}

#[async_trait]
impl StatsSource for ScreeningsCounts {
    async fn counts(&self) -> Result<Vec<(PlatformCount, u64)>, AppError> {
        let (nights, events) = store::counts::platform_counts(&self.db).await?;
        Ok(vec![
            (
                PlatformCount::MovieNights,
                u64::try_from(nights).unwrap_or_default(),
            ),
            (
                PlatformCount::FilmEvents,
                u64::try_from(events).unwrap_or_default(),
            ),
        ])
    }
}
