//! Where the group suggestions of a Movie Night come from (design C3).

use std::collections::HashMap;

use async_trait::async_trait;
use catalog::{CatalogService, FilmSummary};
use kernel::{AppError, FilmId, PersonId, UserId};
use recommender::RecommenderService;

use crate::domain::TieScore;
use serde::Serialize;
use utoipa::ToSchema;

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

    /// The group scores of `films` for `group`, for a tie (V4). `None` when the engine cannot
    /// answer; a film left out has no score. Either way the candidate added first wins.
    async fn scores(
        &self,
        group: &[UserId],
        films: &[FilmId],
    ) -> Result<Option<HashMap<FilmId, TieScore>>, AppError>;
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

    async fn scores(
        &self,
        group: &[UserId],
        films: &[FilmId],
    ) -> Result<Option<HashMap<FilmId, TieScore>>, AppError> {
        Ok(self.0.group_scores(group, films).await?.map(|scores| {
            scores
                .into_iter()
                .map(|(film, score)| {
                    (
                        film,
                        TieScore {
                            passes_floor: score.passes_floor,
                            mean: f64::from(score.mean),
                        },
                    )
                })
                .collect()
        }))
    }
}

/// A film as a Movie Night or Film Event card shows it (FR-13.5, FR-14.2), from the
/// catalogue's summaries. `runtime_minutes` is `None` until the film's details are stored
/// (FR-05.14); the overview is on the film page (`GET /api/films/{id}`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct ScreeningFilm {
    #[schema(value_type = i64)]
    pub id: FilmId,
    pub title: String,
    pub original_title: String,
    pub release_year: Option<i32>,
    /// TMDB image path (`/abc.jpg`); clients build the image URL.
    pub poster_path: Option<String>,
    pub runtime_minutes: Option<i32>,
    /// Directors in credit order; empty until catalog stored the film's details.
    pub directors: Vec<ScreeningPerson>,
    /// "Where to watch" in the viewer's country (`Me.country`, set in Settings), in catalog's
    /// platform order; empty when unknown.
    pub platforms: Vec<ScreeningPlatform>,
}

/// A person of a film (catalog's id, `GET /api/people/{id}`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct ScreeningPerson {
    #[schema(value_type = i64)]
    pub id: PersonId,
    pub name: String,
}

/// A platform that offers the film (the same fields as catalog's `PlatformDto`; BG-SCR-07).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct ScreeningPlatform {
    /// catalog's platform key (`netflix`, `prime_video`, ..., `mubi`): picks the icon.
    pub key: String,
    pub name: String,
    /// The platform's search for the film.
    pub search_url: String,
    /// Stream, rent, buy (catalog BG-CAT-08), at least one.
    pub kinds: Vec<catalog::WatchKind>,
    /// TMDB logo path; `null`: the client's own icon for `key`.
    pub logo_path: Option<String>,
}

impl From<FilmSummary> for ScreeningFilm {
    fn from(film: FilmSummary) -> Self {
        Self {
            id: film.id,
            title: film.title,
            original_title: film.original_title,
            release_year: film.release_year,
            poster_path: film.poster_path,
            runtime_minutes: film.runtime_minutes,
            directors: film
                .directors
                .into_iter()
                .map(|director| ScreeningPerson {
                    id: director.id,
                    name: director.name,
                })
                .collect(),
            // Contract placeholder (BG-SCR-07): the platforms come with catalog's
            // `platform_links` and the viewer's country.
            platforms: Vec::new(),
        }
    }
}

/// The cards of `films` from the catalogue, in one lookup.
pub(crate) struct FilmCards(HashMap<FilmId, FilmSummary>);

impl FilmCards {
    pub(crate) async fn of(
        catalog: &CatalogService,
        films: impl IntoIterator<Item = FilmId>,
    ) -> Result<Self, AppError> {
        let films: Vec<FilmId> = films.into_iter().collect();
        Ok(Self(catalog.summaries(&films).await?))
    }

    /// The card of `film`. Every film of a night or an event is in the catalogue (its foreign
    /// key is `ON DELETE RESTRICT`), so a missing one is a bug.
    pub(crate) fn get(&self, film: FilmId) -> Result<ScreeningFilm, AppError> {
        self.0
            .get(&film)
            .cloned()
            .map(ScreeningFilm::from)
            .ok_or_else(|| AppError::internal(format!("film {} is not in the catalogue", film.0)))
    }
}
