//! Chat's part of the admin statistics (FR-04.7, ADR 0026).

use async_trait::async_trait;
use identity::{PlatformCount, StatsSource};
use kernel::AppError;
use sqlx::PgPool;

use crate::store;

/// Open rooms (not closed by their last member or by moderation) for
/// `identity::AdminService`. Holds only the pool, so no reference cycle with identity.
#[derive(Clone)]
pub struct ChatCounts {
    db: PgPool,
}

impl ChatCounts {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }
}

#[async_trait]
impl StatsSource for ChatCounts {
    async fn counts(&self) -> Result<Vec<(PlatformCount, u64)>, AppError> {
        let rooms = store::count_rooms(&self.db).await?;
        Ok(vec![(
            PlatformCount::Rooms,
            u64::try_from(rooms).unwrap_or_default(),
        )])
    }
}
