//! Where the group suggestions of a Movie Night come from (design C3).

use async_trait::async_trait;
use kernel::{AppError, FilmId, UserId};
use recommender::RecommenderService;

/// Films for a group of participants, best first (C3). [`RecommendedFilms`] implements it with
/// `recommender`'s `group_suggestions`; tests pass a fake.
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

/// The recommender's group list (FR-10.3, FR-13.4): no film a participant watched, best group
/// score first. Without a model or enough ratings the recommender answers popular films itself
/// and errs only when that list fails too (NFR-22, C4).
pub struct RecommendedFilms(RecommenderService);

impl RecommendedFilms {
    pub fn new(recommender: RecommenderService) -> Self {
        Self(recommender)
    }
}

#[async_trait]
impl GroupFilms for RecommendedFilms {
    async fn suggestions(
        &self,
        group: &[UserId],
        exclude: &[FilmId],
        limit: usize,
    ) -> Result<Vec<FilmId>, AppError> {
        Ok(self.0.group_suggestions(group, exclude, limit).await?.films)
    }
}
