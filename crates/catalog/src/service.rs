use std::collections::{HashMap, HashSet};

use kernel::{AppError, FilmId, PersonId};
use sqlx::PgPool;

use crate::{
    domain::{self, Director, FilmSummary},
    store,
};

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
                    };
                    (FilmId(id), summary)
                },
            )
            .collect())
    }
}
