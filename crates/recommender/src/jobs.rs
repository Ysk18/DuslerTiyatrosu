//! Background work of the recommender: the twin-list recompute (FR-09.1) and the events that
//! trigger it. `services/api` schedules [`RECOMPUTE_EVERY`] and forwards events.
//!
//! A new rating marks its user dirty. The job runs only when someone is dirty, but then it
//! refits the model on **all** ratings and rewrites **every** user's list: the SVD is global, so
//! one user's new rating moves everyone's taste vectors, and rewriting only the dirty users would
//! leave lists that disagree (A lists B at 0.5 while B's stored list still shows A at 0.3).

use std::time::Duration;

use kernel::{AppError, DomainEvent, UserId};

use crate::service::RecommenderService;
use crate::store;
use crate::taste::TasteModel;

/// How often `services/api` runs [`RecommenderService::recompute_twins`] (project plan).
pub const RECOMPUTE_EVERY: Duration = Duration::from_secs(15 * 60);

impl RecommenderService {
    /// Reacts to an event from another area. Receiving the same event twice is harmless.
    pub async fn handle_event(&self, event: &DomainEvent) -> Result<(), AppError> {
        if let DomainEvent::RatingLogged { user, .. } = event {
            store::mark_dirty(&self.db, *user).await?;
        }
        Ok(())
    }

    /// Recomputes and stores the twin lists if any user's ratings changed since the last run.
    /// Returns the number of lists written (0 when nothing changed).
    ///
    /// If the run fails, the dirty marks are put back, so the next run tries again, and the
    /// stored lists stay as they were.
    pub async fn recompute_twins(&self) -> Result<usize, AppError> {
        let dirty = store::take_dirty_users(&self.db).await?;
        if dirty.is_empty() {
            return Ok(0);
        }
        match self.rewrite_all_lists(&dirty).await {
            Ok(written) => Ok(written),
            Err(error) => {
                for &user in &dirty {
                    store::mark_dirty(&self.db, user).await?;
                }
                Err(error)
            }
        }
    }

    async fn rewrite_all_lists(&self, dirty: &[UserId]) -> Result<usize, AppError> {
        let ratings = self.ratings.all_ratings().await?;
        // The SVD takes CPU time; keep it off the threads that serve requests.
        let model = tokio::task::spawn_blocking(move || TasteModel::fit(&ratings))
            .await
            .map_err(AppError::internal)?;

        let users = model.matrix().users();
        for &user in users {
            store::replace_twins(&self.db, user, &model.twins(user)).await?;
        }
        // A dirty user without ratings any more has no list.
        let mut written = users.len();
        for &user in dirty {
            if model.matrix().user_index(user).is_none() {
                store::replace_twins(&self.db, user, &[]).await?;
                written += 1;
            }
        }
        Ok(written)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex};

    use async_trait::async_trait;
    use kernel::{EventBus, FilmId};
    use sqlx::PgPool;
    use tokio::task::JoinHandle;
    use uuid::Uuid;

    use super::*;
    use crate::Ratings;
    use crate::service::RatingsSource;
    use crate::thresholds::MIN_RATINGS;

    fn user(n: u128) -> UserId {
        UserId(Uuid::from_u128(n))
    }

    /// Users 1 and 2 like the first half of the films, user 3 the second half; each rates
    /// enough films to get a list.
    fn three_users() -> HashMap<UserId, Ratings> {
        let films = MIN_RATINGS as i64 + 2;
        let rate = |loves_first_half: bool, offset: f32| -> Ratings {
            (0..films)
                .map(|f| {
                    let first = f < films / 2;
                    let stars = if first == loves_first_half { 4.5 } else { 1.5 };
                    (FilmId(f + 1), stars - offset * (f % 2) as f32)
                })
                .collect()
        };
        HashMap::from([
            (user(1), rate(true, 0.0)),
            (user(2), rate(true, 0.5)),
            (user(3), rate(false, 0.0)),
        ])
    }

    fn service(db: PgPool, ratings: HashMap<UserId, Ratings>) -> RecommenderService {
        RecommenderService::new(db, EventBus::default(), Arc::new(ratings))
    }

    struct Unavailable;

    #[async_trait]
    impl RatingsSource for Unavailable {
        async fn all_ratings(&self) -> Result<HashMap<UserId, Ratings>, AppError> {
            Err(AppError::internal("ratings unavailable"))
        }
    }

    /// Logs a rating for `user` while the job is reading the ratings, as a real user could. The
    /// mark runs on its own task (like the event handler), so the job does not wait for it.
    struct RatesDuringRun {
        db: PgPool,
        ratings: HashMap<UserId, Ratings>,
        user: UserId,
        marking: Mutex<Option<JoinHandle<()>>>,
    }

    #[async_trait]
    impl RatingsSource for RatesDuringRun {
        async fn all_ratings(&self) -> Result<HashMap<UserId, Ratings>, AppError> {
            let (db, user) = (self.db.clone(), self.user);
            let marking = tokio::spawn(async move { store::mark_dirty(&db, user).await.unwrap() });
            *self.marking.lock().unwrap() = Some(marking);
            Ok(self.ratings.clone())
        }
    }

    async fn rating_logged(service: &RecommenderService, n: u128) {
        let event = DomainEvent::RatingLogged {
            user: user(n),
            film: FilmId(1),
        };
        service.handle_event(&event).await.unwrap();
    }

    #[sqlx::test(migrations = "../../db/migrations")]
    async fn nothing_is_recomputed_while_no_rating_changed(db: PgPool) {
        let service = service(db.clone(), three_users());
        assert_eq!(service.recompute_twins().await.unwrap(), 0);
        assert!(store::twins(&db, user(1)).await.unwrap().is_empty());
    }

    #[sqlx::test(migrations = "../../db/migrations")]
    async fn a_logged_rating_rewrites_every_users_list(db: PgPool) {
        let ratings = three_users();
        let service = service(db.clone(), ratings.clone());
        rating_logged(&service, 1).await;

        assert_eq!(service.recompute_twins().await.unwrap(), 3);

        let model = TasteModel::fit(&ratings);
        for n in 1..=3 {
            let stored = store::twins(&db, user(n)).await.unwrap();
            let expected = model.twins(user(n));
            let ids = |t: &[crate::taste::Twin]| t.iter().map(|t| t.user).collect::<Vec<_>>();
            assert_eq!(ids(&stored), ids(&expected), "user {n}");
            for (s, e) in stored.iter().zip(&expected) {
                assert!((s.score - e.score).abs() < 1e-6);
            }
        }
        assert_eq!(store::twins(&db, user(1)).await.unwrap()[0].user, user(2));
        // The marks were used up: the next run has nothing to do.
        assert_eq!(service.recompute_twins().await.unwrap(), 0);
    }

    #[sqlx::test(migrations = "../../db/migrations")]
    async fn a_failed_run_keeps_the_lists_and_retries_next_time(db: PgPool) {
        let working = service(db.clone(), three_users());
        rating_logged(&working, 1).await;
        working.recompute_twins().await.unwrap();
        let before = store::twins(&db, user(1)).await.unwrap();

        let failing =
            RecommenderService::new(db.clone(), EventBus::default(), Arc::new(Unavailable));
        rating_logged(&failing, 2).await;
        assert!(failing.recompute_twins().await.is_err());

        let after = store::twins(&db, user(1)).await.unwrap();
        assert_eq!(after.len(), before.len());
        assert_eq!(store::take_dirty_users(&db).await.unwrap(), [user(2)]);
    }

    #[sqlx::test(migrations = "../../db/migrations")]
    async fn a_user_without_ratings_loses_their_list(db: PgPool) {
        let mut ratings = three_users();
        let service_before = service(db.clone(), ratings.clone());
        rating_logged(&service_before, 3).await;
        service_before.recompute_twins().await.unwrap();
        assert!(!store::twins(&db, user(3)).await.unwrap().is_empty());

        ratings.remove(&user(3));
        let service_after = service(db.clone(), ratings);
        rating_logged(&service_after, 3).await;
        service_after.recompute_twins().await.unwrap();

        assert!(store::twins(&db, user(3)).await.unwrap().is_empty());
        let others = store::twins(&db, user(1)).await.unwrap();
        assert!(others.iter().all(|t| t.user != user(3)));
    }

    /// Risk 7: the same `RatingLogged` arriving twice marks the user once.
    ///
    /// Protects: FR-09.1 (scores refreshed after the job), the kernel event rule (handlers are
    /// harmless when an event repeats).
    #[sqlx::test(migrations = "../../db/migrations")]
    async fn only_rating_events_mark_a_user(db: PgPool) {
        let service = service(db.clone(), three_users());
        let other = DomainEvent::UserSuspended { user: user(1) };
        service.handle_event(&other).await.unwrap();
        assert!(store::take_dirty_users(&db).await.unwrap().is_empty());

        rating_logged(&service, 1).await;
        rating_logged(&service, 1).await;
        assert_eq!(store::take_dirty_users(&db).await.unwrap(), [user(1)]);
    }

    /// Risk 8: a user logs a rating while the job runs. The run uses the ratings it read, and
    /// the new rating is left for the next run, never lost.
    ///
    /// Protects: FR-09.1 ("scores are refreshed after each run of the job").
    #[sqlx::test(migrations = "../../db/migrations")]
    async fn a_rating_logged_during_a_run_is_left_for_the_next_run(db: PgPool) {
        let source = Arc::new(RatesDuringRun {
            db: db.clone(),
            ratings: three_users(),
            user: user(1),
            marking: Mutex::new(None),
        });
        let service = RecommenderService::new(db.clone(), EventBus::default(), source.clone());
        rating_logged(&service, 1).await;

        assert_eq!(service.recompute_twins().await.unwrap(), 3);

        let marking = source.marking.lock().unwrap().take().expect("ratings read");
        marking.await.unwrap();
        assert_eq!(store::take_dirty_users(&db).await.unwrap(), [user(1)]);
    }
}
