//! Where the group suggestions of a Movie Night come from (design C3).

use async_trait::async_trait;
use catalog::CatalogService;
use kernel::{AppError, FilmId, UserId};

/// Films for a group of participants, best first (C3). `recommender`'s `group_suggestions`
/// (recommender spec 2026-11-16, §3.3) will implement it; until then [`PopularFilms`] does,
/// which is the answer the recommender gives without a model anyway (NFR-22). Tests pass a fake.
#[async_trait]
pub trait GroupFilms: Send + Sync {
    /// At most `limit` films for `group`, none of them in `exclude`. The group is already
    /// checked for membership and leaves out suspended users.
    async fn suggestions(
        &self,
        group: &[UserId],
        exclude: &[FilmId],
        limit: usize,
    ) -> Result<Vec<FilmId>, AppError>;
}

/// The catalogue's popular films, for every group alike (NFR-22).
pub struct PopularFilms(CatalogService);

impl PopularFilms {
    pub fn new(catalog: CatalogService) -> Self {
        Self(catalog)
    }
}

#[async_trait]
impl GroupFilms for PopularFilms {
    async fn suggestions(
        &self,
        _group: &[UserId],
        exclude: &[FilmId],
        limit: usize,
    ) -> Result<Vec<FilmId>, AppError> {
        let wanted = u32::try_from(limit + exclude.len()).unwrap_or(u32::MAX);
        let films = self.0.popular(wanted).await?;
        Ok(films
            .into_iter()
            .filter(|film| !exclude.contains(film))
            .take(limit)
            .collect())
    }
}
