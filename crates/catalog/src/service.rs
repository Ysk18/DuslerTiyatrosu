use kernel::{AppError, FilmId};
use sqlx::PgPool;

use crate::{domain, store};

/// Use cases of the catalog area. Other crates reach catalog data only through this type.
#[derive(Clone)]
pub struct CatalogService {
    db: PgPool,
}

impl CatalogService {
    pub fn new(db: PgPool) -> Self {
        Self { db }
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
}
