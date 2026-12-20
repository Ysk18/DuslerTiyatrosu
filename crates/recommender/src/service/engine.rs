//! The taste model in memory (plan part 6): the film side of the latest stored model
//! (`FilmSpace`, for fold-ins) and every listed user's taste vector (`TwinIndex`, for twin lists).
//!
//! The stored model (`store::model`) is the truth; memory follows it. A user's new ratings are
//! folded in against the model in memory, written to the store under that model's version and
//! only then put into the index. If the store has a newer model (a refit, or another instance),
//! the write is refused: the newer model is loaded and the fold-in done again on it.

use std::collections::{HashMap, HashSet};
use std::sync::{PoisonError, RwLockReadGuard, RwLockWriteGuard};

use identity::Scope;

use kernel::{AppError, FilmId, UserId};

use super::RecommenderService;
use crate::Ratings;
use crate::recommend::{self, AlsoLiked};
use crate::store;
use crate::store::model::ModelVersion;
use crate::taste::{FilmSpace, SavedModel, TasteModel, TasteVector, Twin};
use crate::thresholds::ALSO_LIKED_LEN;
use crate::twin_index::TwinIndex;

/// One model in memory.
pub(crate) struct Engine {
    pub(crate) version: ModelVersion,
    space: FilmSpace,
    index: TwinIndex,
    /// "Also liked" lists of the model (D6).
    also_liked: AlsoLiked,
}

impl Engine {
    fn from_saved(version: ModelVersion, saved: &SavedModel) -> Self {
        let mut index = TwinIndex::new(saved.k());
        for vector in &saved.users {
            index.upsert(vector);
        }
        Self {
            version,
            space: FilmSpace::from_saved(saved),
            index,
            also_liked: saved.also_liked.clone(),
        }
    }
}

/// How often a fold-in is tried when the model changes under it; the second try runs on the
/// model just loaded, so only a refit finishing in that short time makes it fail.
const FOLD_IN_ATTEMPTS: usize = 2;

impl RecommenderService {
    fn read_engine(&self) -> RwLockReadGuard<'_, Option<Engine>> {
        self.engine.read().unwrap_or_else(PoisonError::into_inner)
    }

    fn write_engine(&self) -> RwLockWriteGuard<'_, Option<Engine>> {
        self.engine.write().unwrap_or_else(PoisonError::into_inner)
    }

    /// Version of the model in memory.
    pub(crate) fn engine_version(&self) -> Option<ModelVersion> {
        self.read_engine().as_ref().map(|engine| engine.version)
    }

    /// Puts `engine` in memory unless a newer model is there already.
    fn install(&self, engine: Engine) {
        let mut slot = self.write_engine();
        if slot
            .as_ref()
            .is_none_or(|current| current.version < engine.version)
        {
            *slot = Some(engine);
        }
    }

    /// Loads the stored model when none is in memory. `false` when nothing is stored yet.
    pub(crate) async fn ensure_engine(&self) -> Result<bool, AppError> {
        if self.engine_version().is_some() {
            return Ok(true);
        }
        self.reload().await
    }

    /// Loads the latest stored model into memory. `false` when nothing is stored yet.
    async fn reload(&self) -> Result<bool, AppError> {
        let Some((version, saved)) = store::model::load_model(&self.db).await? else {
            return Ok(false);
        };
        let engine = tokio::task::spawn_blocking(move || Engine::from_saved(version, &saved))
            .await
            .map_err(AppError::internal)?;
        self.install(engine);
        Ok(true)
    }

    /// Runs `compute` on the film side of the model in memory; `None` when there is no model.
    /// Takes the read lock, so `compute` must not wait on anything.
    pub(crate) fn with_space<R>(&self, compute: impl FnOnce(&FilmSpace) -> R) -> Option<R> {
        self.read_engine()
            .as_ref()
            .map(|engine| compute(&engine.space))
    }

    /// The "also liked" list of `film` from the model in memory: `(other film, likers)`, most
    /// liked first. Empty when there is no model or the film has no list.
    pub(crate) fn also_liked_from_memory(&self, film: FilmId) -> Vec<(FilmId, u32)> {
        self.read_engine()
            .as_ref()
            .and_then(|engine| engine.also_liked.get(&film).cloned())
            .unwrap_or_default()
    }

    /// The pair scores of `user` with each of `others` that has one (`TwinIndex::pair_score`),
    /// read under one lock. Empty when there is no model.
    pub(crate) fn pair_scores_from_index(
        &self,
        user: UserId,
        others: &[UserId],
    ) -> HashMap<UserId, f32> {
        self.read_engine()
            .as_ref()
            .map(|engine| {
                others
                    .iter()
                    .filter_map(|&other| Some((other, engine.index.pair_score(user, other)?)))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// The twin list of `user` from the index, leaving out users for whom `skip` is true.
    /// Empty when there is no model yet or the user is not listed.
    pub(crate) fn twins_from_index(
        &self,
        user: UserId,
        skip: impl Fn(UserId) -> bool,
    ) -> Vec<Twin> {
        self.read_engine()
            .as_ref()
            .map(|engine| engine.index.twins(user, skip))
            .unwrap_or_default()
    }

    /// Fits a new model on all ratings, stores it and puts it in memory. Returns the number of
    /// listed users (0, and nothing changed, when there are no ratings).
    pub(crate) async fn refit(&self) -> Result<usize, AppError> {
        let ratings = self.ratings.all_ratings().await?;
        if ratings.is_empty() {
            return Ok(0);
        }
        let public = self.public_diaries(&ratings).await?;
        // The SVD takes CPU time; keep it off the threads that serve requests.
        let saved = tokio::task::spawn_blocking(move || {
            let mut saved = TasteModel::fit(&ratings).to_saved();
            let likers: HashMap<UserId, Ratings> = match public {
                Some(public) => ratings
                    .into_iter()
                    .filter(|(user, _)| public.contains(user))
                    .collect(),
                None => ratings,
            };
            saved.also_liked = recommend::also_liked(&likers, ALSO_LIKED_LEN);
            saved
        })
        .await
        .map_err(AppError::internal)?;
        let version = store::model::save_model(&self.db, &saved).await?;
        let listed = saved.users.len();
        let engine = tokio::task::spawn_blocking(move || Engine::from_saved(version, &saved))
            .await
            .map_err(AppError::internal)?;
        self.install(engine);
        Ok(listed)
    }

    /// The raters whose diary anyone may see (`AccessPolicy::visible_owners` for an anonymous
    /// viewer, `Scope::Diary`): only they count for "also liked", a list anyone can read without
    /// a login, so colluding accounts cannot use it to learn what a private user liked (SR-39,
    /// #292, choice 78). `None` without [`RecommenderService::with_people`] (engine-only crate
    /// tests): every rater counts. The taste model itself still learns from every rating.
    async fn public_diaries(
        &self,
        ratings: &HashMap<UserId, Ratings>,
    ) -> Result<Option<HashSet<UserId>>, AppError> {
        let Some(people) = &self.people else {
            return Ok(None);
        };
        let raters: Vec<UserId> = ratings.keys().copied().collect();
        let public = people
            .identity
            .policy()
            .visible_owners(None, &raters, Scope::Diary)
            .await?;
        Ok(Some(public))
    }

    /// Folds `users` in with their current ratings: stores each new taste vector (or removes it
    /// under `MIN_RATINGS`) and updates the index. Returns the number of users folded in; 0 when
    /// there is no model yet (the first fit covers them).
    pub(crate) async fn fold_in_users(&self, users: &[UserId]) -> Result<usize, AppError> {
        if users.is_empty() || !self.ensure_engine().await? {
            return Ok(0);
        }
        let ratings = self.ratings.ratings_of(users).await?;
        let none = Ratings::new();
        for _ in 0..FOLD_IN_ATTEMPTS {
            let folded = self.read_engine().as_ref().map(|engine| {
                let vectors: Vec<(UserId, Option<TasteVector>)> = users
                    .iter()
                    .map(|&user| {
                        let mine = ratings.get(&user).unwrap_or(&none);
                        (user, engine.space.fold_in(user, mine))
                    })
                    .collect();
                (engine.version, vectors)
            });
            let Some((version, vectors)) = folded else {
                return Ok(0);
            };

            if self.store_vectors(version, &vectors).await? {
                let mut slot = self.write_engine();
                if let Some(engine) = slot.as_mut().filter(|e| e.version == version) {
                    for (user, vector) in &vectors {
                        match vector {
                            Some(vector) => engine.index.upsert(vector),
                            None => {
                                engine.index.remove(*user);
                            }
                        }
                    }
                }
                // If a newer model is in memory already, it was saved after these writes: it
                // holds these ratings, or their users are marked and folded in again.
                return Ok(vectors.len());
            }
            // The store has a newer model: load it and fold in again on it.
            self.reload().await?;
        }
        Err(AppError::internal(
            "the taste model changed during every fold-in attempt",
        ))
    }

    /// Writes the vectors under `version`. `false` as soon as `version` is not current any more.
    async fn store_vectors(
        &self,
        version: ModelVersion,
        vectors: &[(UserId, Option<TasteVector>)],
    ) -> Result<bool, AppError> {
        for (user, vector) in vectors {
            let current = match vector {
                Some(vector) => store::model::upsert_user_vector(&self.db, version, vector).await?,
                None => store::model::remove_user_vector(&self.db, version, *user).await?,
            };
            if !current {
                return Ok(false);
            }
        }
        Ok(true)
    }
}
