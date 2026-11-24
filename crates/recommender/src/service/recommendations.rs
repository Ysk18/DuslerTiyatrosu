//! Film recommendations (T-10): the "For you" list and its fallback to popular films
//! (FR-10.1, FR-10.4), and "People who liked this also liked" (FR-10.2).

use std::collections::HashSet;

use kernel::{Actor, AppError, FilmId};
use serde::Serialize;
use utoipa::ToSchema;

use super::RecommenderService;
use crate::domain::recommend;
use crate::thresholds::{FOR_YOU_LEN, MIN_RATINGS};

/// Most popular films one call asks for: `catalog`'s own maximum (`POPULAR_MAX_LIMIT`, 100).
const POPULAR_MAX: usize = 100;

/// Which list a [`Recommendations`] answer is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum RecommendationSource {
    /// Computed from the user's taste.
    Personal,
    /// Popular films (FR-10.4): see `reason`.
    Popular,
}

/// Why popular films were returned instead of a personal list (D8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum FallbackReason {
    /// The user has rated too few films; the client asks them to rate more (UC-10.1 A1).
    TooFewRatings,
    /// The recommendation engine cannot answer right now (no model yet, or a failed read).
    Unavailable,
}

/// A list of recommended films, best first. Film details come from `catalog`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct Recommendations {
    pub source: RecommendationSource,
    /// Set only when `source` is `popular`.
    pub reason: Option<FallbackReason>,
    #[schema(value_type = Vec<i64>)]
    pub films: Vec<FilmId>,
}

/// What the engine could compute for one request.
enum Personal {
    List(Vec<FilmId>),
    Fallback(FallbackReason),
}

impl RecommenderService {
    /// The actor's "For you" list (FR-10.1, UC-10.1): films they have not watched, by their
    /// predicted rating, at most `FOR_YOU_LEN`. With fewer than `MIN_RATINGS` ratings the model
    /// knows, or when the engine cannot answer, popular films they have not watched (FR-10.4,
    /// D8). Only a failure of the popular list itself is an error (NFR-22).
    pub async fn for_you(&self, actor: &Actor) -> Result<Recommendations, AppError> {
        let mut watched = HashSet::new();
        match self.personal_for_you(actor, &mut watched).await {
            Ok(Personal::List(films)) => Ok(Recommendations {
                source: RecommendationSource::Personal,
                reason: None,
                films,
            }),
            Ok(Personal::Fallback(reason)) => self.popular_for(reason, &watched).await,
            Err(error) => {
                // No user id or rating in the log (security pass).
                tracing::warn!(%error, "personal recommendations unavailable; popular films instead");
                self.popular_for(FallbackReason::Unavailable, &watched)
                    .await
            }
        }
    }

    /// The personal list, or why there is none. Fills `watched` for the fallback.
    async fn personal_for_you(
        &self,
        actor: &Actor,
        watched: &mut HashSet<FilmId>,
    ) -> Result<Personal, AppError> {
        // Reads first; the engine lock is taken only for the computation.
        let mine = self
            .ratings
            .ratings_of(&[actor.id])
            .await?
            .remove(&actor.id)
            .unwrap_or_default();
        watched.extend(mine.keys().copied());
        if let Some(films) = self
            .ratings
            .watched_films(&[actor.id])
            .await?
            .remove(&actor.id)
        {
            watched.extend(films);
        }
        if !self.ensure_engine().await? {
            return Ok(Personal::Fallback(FallbackReason::Unavailable));
        }
        let computed = self.with_space(|space| {
            if space.predictor(&mine).known_count() < MIN_RATINGS {
                Personal::Fallback(FallbackReason::TooFewRatings)
            } else {
                Personal::List(recommend::for_you(space, &mine, watched, FOR_YOU_LEN))
            }
        });
        Ok(computed.unwrap_or(Personal::Fallback(FallbackReason::Unavailable)))
    }

    /// "People who liked this also liked" for `film` (FR-10.2, UC-10.1 step 5): films most often
    /// rated highly by the users who rated `film` highly, at most `ALSO_LIKED_LEN`. The same list
    /// for every viewer, so no actor is needed; it never shows who liked what. Memory only;
    /// empty before the first model and for a film without a list.
    ///
    /// Temporary: an unknown film id also gets an empty list until `catalog` offers a lookup
    /// (then the route answers `404`, plan part 6).
    pub async fn also_liked(&self, film: FilmId) -> Result<Vec<FilmId>, AppError> {
        self.ensure_engine().await?;
        Ok(self
            .also_liked_from_memory(film)
            .into_iter()
            .map(|(other, _)| other)
            .collect())
    }

    /// Popular films minus `watched`, at most `FOR_YOU_LEN`.
    async fn popular_for(
        &self,
        reason: FallbackReason,
        watched: &HashSet<FilmId>,
    ) -> Result<Recommendations, AppError> {
        // Ask for enough films to fill the list after the watched ones are dropped.
        let wanted = (FOR_YOU_LEN + watched.len()).min(POPULAR_MAX) as u32;
        let films = self
            .popular
            .popular(wanted)
            .await?
            .into_iter()
            .filter(|film| !watched.contains(film))
            .take(FOR_YOU_LEN)
            .collect();
        Ok(Recommendations {
            source: RecommendationSource::Popular,
            reason: Some(reason),
            films,
        })
    }
}
