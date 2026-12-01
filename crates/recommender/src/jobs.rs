//! Background work of the recommender: keeping the taste model current (FR-09.1). `services/api`
//! runs [`RecommenderService::recompute_twins`] every [`RECOMPUTE_EVERY`] and forwards events.
//!
//! - A new rating (`RatingLogged`) marks its user dirty and folds them in at once (D7): their
//!   taste vector is recomputed against the current model, stored, and their own and everyone
//!   else's twin lists change on the next request. Nothing else is recomputed.
//! - The job is the safety net and the refit clock. It folds in every marked user again (a
//!   fold-in that failed) and refits the model on all ratings when ratings changed since the last
//!   fit and that fit is at least `REFIT_EVERY` old (D6, every hour). A refit is needed for films
//!   the model has not seen yet and for the drift of fold-ins.
//! - When the event channel overflows, the dropped events' users are not known, so nobody is
//!   marked: [`RecommenderService::note_events_missed`] makes the next run mark the model changed,
//!   and the next due refit, which reads all ratings, picks the lost ratings up (fix B).
//! - Users who rate during a refit are marked again and folded in on the new model right after it.

use std::sync::atomic::Ordering;
use std::time::Duration;

use kernel::{AppError, DomainEvent, UserId};

use crate::service::RecommenderService;
use crate::store;
use crate::thresholds::REFIT_EVERY;

/// How often `services/api` runs [`RecommenderService::recompute_twins`] (project plan). Since
/// fold-ins happen when a rating arrives, this only catches dropped events and starts refits.
pub const RECOMPUTE_EVERY: Duration = Duration::from_secs(15 * 60);

impl RecommenderService {
    /// Reacts to an event from another area. Receiving the same event twice is harmless.
    ///
    /// A rating marks its user and folds them in at once (D7). The mark stays for the job, which
    /// folds the user in again if this fold-in failed and counts the change for the next refit.
    pub async fn handle_event(&self, event: &DomainEvent) -> Result<(), AppError> {
        if let DomainEvent::RatingLogged { user, .. } = event {
            store::mark_dirty(&self.db, *user).await?;
            self.fold_in_users(&[*user]).await?;
        }
        Ok(())
    }

    /// Records that the event channel dropped events (fix B). Their users are unknown, so the
    /// next run marks the model changed instead, and the next due refit (D6) reads every rating.
    /// The flag is kept in memory, not in the store: the job runs one at a time, so a refit
    /// running now cannot save a new model over it.
    pub fn note_events_missed(&self) {
        self.events_missed.store(true, Ordering::Release);
    }

    /// Keeps the taste model current: fits the first model, refits when due (D6), and folds in
    /// every user marked since the last run. Returns the number of users whose taste vector was
    /// written (0 when nothing changed).
    ///
    /// If the run fails, the marks (and a missed-events note) are put back, so the next run tries
    /// again, and the model in memory and in the store stays as it was.
    pub async fn recompute_twins(&self) -> Result<usize, AppError> {
        // Forget idle keys of the match request limit (identity's limiter rules).
        self.request_limit.retain_recent();
        let dirty = store::take_dirty_users(&self.db).await?;
        let missed = self.events_missed.swap(false, Ordering::AcqRel);
        let result = self.refresh(&dirty, missed).await;
        if missed && result.is_err() {
            self.note_events_missed();
        }
        self.or_mark_again(&dirty, result).await
    }

    async fn refresh(&self, dirty: &[UserId], events_missed: bool) -> Result<usize, AppError> {
        let version = if self.ensure_engine().await? {
            self.engine_version()
        } else {
            None
        };
        let refit_now = match version {
            // No model yet: the first one is fitted on all ratings.
            None => true,
            Some(version) => {
                if !dirty.is_empty() || events_missed {
                    store::model::note_ratings_changed(&self.db, version).await?;
                }
                store::model::refit_due(&self.db, version, REFIT_EVERY).await?
            }
        };
        if !refit_now {
            return self.fold_in_users(dirty).await;
        }

        let listed = self.refit().await?;
        // Users who rated while the model was fitted are marked again: fold them in on the new
        // model now instead of at the next run.
        let late = store::take_dirty_users(&self.db).await?;
        let folded = self
            .or_mark_again(&late, self.fold_in_late(&late).await)
            .await?;
        Ok(listed + folded)
    }

    async fn fold_in_late(&self, late: &[UserId]) -> Result<usize, AppError> {
        if late.is_empty() {
            return Ok(0);
        }
        if let Some(version) = self.engine_version() {
            store::model::note_ratings_changed(&self.db, version).await?;
        }
        self.fold_in_users(late).await
    }

    /// Passes `result` on; on an error, marks `users` again first so the next run retries them.
    async fn or_mark_again(
        &self,
        users: &[UserId],
        result: Result<usize, AppError>,
    ) -> Result<usize, AppError> {
        if result.is_err() {
            for &user in users {
                store::mark_dirty(&self.db, user).await?;
            }
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex};

    use async_trait::async_trait;
    use kernel::{Actor, EventBus, FilmId, Role, SessionId};
    use sqlx::PgPool;
    use tokio::sync::Notify;
    use uuid::Uuid;

    use super::*;
    use crate::Ratings;
    use crate::service::RatingsSource;
    use crate::taste::{FilmSpace, TasteModel, Twin};
    use crate::thresholds::MIN_RATINGS;
    use crate::twin_index::TwinIndex;

    fn user(n: u128) -> UserId {
        UserId(Uuid::from_u128(n))
    }

    fn actor(n: u128) -> Actor {
        Actor {
            id: user(n),
            role: Role::User,
            session: SessionId(Uuid::now_v7()),
        }
    }

    const FILMS: i64 = MIN_RATINGS as i64 + 2;

    fn rate(loves_first_half: bool, offset: f32) -> Ratings {
        (0..FILMS)
            .map(|f| {
                let first = f < FILMS / 2;
                let stars = if first == loves_first_half { 4.5 } else { 1.5 };
                (FilmId(f + 1), stars - offset * (f % 2) as f32)
            })
            .collect()
    }

    /// Users 1 and 2 like the first half of the films, users 3 and 4 the second half; each
    /// rates enough films to be listed.
    fn four_users() -> HashMap<UserId, Ratings> {
        HashMap::from([
            (user(1), rate(true, 0.0)),
            (user(2), rate(true, 0.5)),
            (user(3), rate(false, 0.0)),
            (user(4), rate(false, 0.5)),
        ])
    }

    /// Ratings the test can change while the service runs, as users do.
    #[derive(Clone, Default)]
    struct Live(Arc<Mutex<HashMap<UserId, Ratings>>>);

    impl Live {
        fn new(ratings: HashMap<UserId, Ratings>) -> Self {
            Self(Arc::new(Mutex::new(ratings)))
        }

        fn set(&self, user: UserId, ratings: Option<Ratings>) {
            let mut all = self.0.lock().unwrap();
            match ratings {
                Some(ratings) => all.insert(user, ratings),
                None => all.remove(&user),
            };
        }

        fn snapshot(&self) -> HashMap<UserId, Ratings> {
            self.0.lock().unwrap().clone()
        }
    }

    #[async_trait]
    impl RatingsSource for Live {
        async fn all_ratings(&self) -> Result<HashMap<UserId, Ratings>, AppError> {
            Ok(self.snapshot())
        }

        async fn ratings_of(&self, users: &[UserId]) -> Result<HashMap<UserId, Ratings>, AppError> {
            self.snapshot().ratings_of(users).await
        }
    }

    fn service(db: &PgPool, ratings: &Live) -> RecommenderService {
        RecommenderService::new(db.clone(), EventBus::default(), Arc::new(ratings.clone()))
    }

    struct Unavailable;

    #[async_trait]
    impl RatingsSource for Unavailable {
        async fn all_ratings(&self) -> Result<HashMap<UserId, Ratings>, AppError> {
            Err(AppError::internal("ratings unavailable"))
        }

        async fn ratings_of(&self, _: &[UserId]) -> Result<HashMap<UserId, Ratings>, AppError> {
            Err(AppError::internal("ratings unavailable"))
        }
    }

    async fn rating_logged(service: &RecommenderService, n: u128) -> Result<(), AppError> {
        let event = DomainEvent::RatingLogged {
            user: user(n),
            film: FilmId(1),
        };
        service.handle_event(&event).await
    }

    /// Moves the stored model's fit `hours` into the past, so a refit can be due.
    async fn fitted_hours_ago(db: &PgPool, hours: f64) {
        sqlx::query("UPDATE recommender.models SET fitted_at = now() - make_interval(secs => $1)")
            .bind(hours * 3600.0)
            .execute(db)
            .await
            .unwrap();
    }

    async fn stored_version(db: &PgPool) -> Option<i64> {
        store::model::load_model(db).await.unwrap().map(|(v, _)| v)
    }

    async fn twins(service: &RecommenderService, n: u128) -> Vec<Twin> {
        service.twins(&actor(n)).await.unwrap()
    }

    fn ids(twins: &[Twin]) -> Vec<UserId> {
        twins.iter().map(|t| t.user).collect()
    }

    #[sqlx::test(
        migrations = "../../db/migrations",
        fixtures(path = "../tests/fixtures", scripts("users"))
    )]
    async fn the_first_run_fits_and_runs_without_changes_do_nothing(db: PgPool) {
        let ratings = Live::default();
        let service = service(&db, &ratings);
        assert_eq!(
            service.recompute_twins().await.unwrap(),
            0,
            "no ratings yet"
        );
        assert_eq!(stored_version(&db).await, None);

        for (u, r) in four_users() {
            ratings.set(u, Some(r));
        }
        assert_eq!(service.recompute_twins().await.unwrap(), 4);
        let version = stored_version(&db).await.unwrap();

        fitted_hours_ago(&db, 2.0).await;
        assert_eq!(service.recompute_twins().await.unwrap(), 0);
        assert_eq!(
            stored_version(&db).await,
            Some(version),
            "no refit without a change"
        );
    }

    #[sqlx::test(
        migrations = "../../db/migrations",
        fixtures(path = "../tests/fixtures", scripts("users"))
    )]
    async fn twin_lists_come_from_the_fitted_model(db: PgPool) {
        let service = service(&db, &Live::new(four_users()));
        service.recompute_twins().await.unwrap();

        let model = TasteModel::fit(&four_users());
        for n in 1..=4 {
            let got = twins(&service, n).await;
            let expected = model.twins(user(n));
            assert_eq!(ids(&got), ids(&expected), "user {n}");
            for (g, e) in got.iter().zip(&expected) {
                assert!((g.score - e.score).abs() < 1e-5);
            }
        }
        assert_eq!(twins(&service, 1).await[0].user, user(2));
    }

    /// D7: a new rating changes the lists at once, without a refit.
    #[sqlx::test(
        migrations = "../../db/migrations",
        fixtures(path = "../tests/fixtures", scripts("users"))
    )]
    async fn a_logged_rating_changes_the_lists_at_once(db: PgPool) {
        let ratings = Live::new(four_users());
        let service = service(&db, &ratings);
        service.recompute_twins().await.unwrap();
        let version = stored_version(&db).await;

        // User 4 now rates exactly like user 1.
        ratings.set(user(4), Some(rate(true, 0.0)));
        rating_logged(&service, 4).await.unwrap();

        let first = twins(&service, 1).await[0];
        assert_eq!(first.user, user(4));
        assert!((first.score - 1.0).abs() < 1e-5);
        assert_eq!(twins(&service, 4).await[0].user, user(1));
        assert_eq!(stored_version(&db).await, version, "no refit");

        // The new vector is stored, so another instance (or a restart) sees it too.
        let model = TasteModel::fit(&four_users());
        let expected = model.fold_in(user(4), &rate(true, 0.0)).unwrap();
        let (_, saved) = store::model::load_model(&db).await.unwrap().unwrap();
        assert!(saved.users.contains(&expected));
    }

    /// Risk 12, fix B: a rating whose event was dropped reaches the model at the next due refit,
    /// even if nobody rates again.
    #[sqlx::test(
        migrations = "../../db/migrations",
        fixtures(path = "../tests/fixtures", scripts("users"))
    )]
    async fn a_rating_whose_event_was_dropped_is_in_the_next_due_refit(db: PgPool) {
        let ratings = Live::new(four_users());
        let service = service(&db, &ratings);
        service.recompute_twins().await.unwrap();
        let first = stored_version(&db).await.unwrap();
        assert_eq!(twins(&service, 1).await[0].user, user(2));

        // User 4 now rates exactly like user 1, but the RatingLogged event is dropped.
        ratings.set(user(4), Some(rate(true, 0.0)));
        fitted_hours_ago(&db, 2.0).await;
        service.recompute_twins().await.unwrap();
        assert_eq!(
            stored_version(&db).await,
            Some(first),
            "without the note nothing shows the change"
        );

        // The event loop notes the overflow; the refit still waits for REFIT_EVERY.
        fitted_hours_ago(&db, 0.0).await;
        service.note_events_missed();
        assert_eq!(service.recompute_twins().await.unwrap(), 0);
        assert_eq!(stored_version(&db).await, Some(first), "fitted recently");
        assert_eq!(twins(&service, 1).await[0].user, user(2));

        fitted_hours_ago(&db, 2.0).await;
        assert_eq!(service.recompute_twins().await.unwrap(), 4, "refit");
        assert!(stored_version(&db).await.unwrap() > first);
        assert_eq!(twins(&service, 1).await[0].user, user(4));
    }

    /// A failed run keeps the missed-events note for the next one.
    #[sqlx::test(
        migrations = "../../db/migrations",
        fixtures(path = "../tests/fixtures", scripts("users"))
    )]
    async fn a_failed_run_keeps_the_missed_events_note(db: PgPool) {
        let service =
            RecommenderService::new(db.clone(), EventBus::default(), Arc::new(Unavailable));
        service.note_events_missed();
        assert!(service.recompute_twins().await.is_err());
        assert!(service.events_missed.load(Ordering::Acquire));
    }

    /// D6: a refit happens only when ratings changed and the last fit is an hour old.
    #[sqlx::test(
        migrations = "../../db/migrations",
        fixtures(path = "../tests/fixtures", scripts("users"))
    )]
    async fn the_model_is_refitted_hourly_and_only_after_a_change(db: PgPool) {
        let ratings = Live::new(four_users());
        let service = service(&db, &ratings);
        service.recompute_twins().await.unwrap();
        let first = stored_version(&db).await.unwrap();

        ratings.set(user(4), Some(rate(true, 1.0)));
        rating_logged(&service, 4).await.unwrap();
        assert_eq!(
            service.recompute_twins().await.unwrap(),
            1,
            "folded in only"
        );
        assert_eq!(stored_version(&db).await, Some(first), "fitted recently");

        fitted_hours_ago(&db, 2.0).await;
        assert_eq!(service.recompute_twins().await.unwrap(), 4, "refit");
        let second = stored_version(&db).await.unwrap();
        assert!(second > first);
        assert_eq!(service.engine_version(), Some(second));

        fitted_hours_ago(&db, 2.0).await;
        service.recompute_twins().await.unwrap();
        assert_eq!(
            stored_version(&db).await,
            Some(second),
            "nothing changed since"
        );
    }

    #[sqlx::test(
        migrations = "../../db/migrations",
        fixtures(path = "../tests/fixtures", scripts("users"))
    )]
    async fn a_failed_run_keeps_the_model_and_the_marks(db: PgPool) {
        let working = service(&db, &Live::new(four_users()));
        working.recompute_twins().await.unwrap();
        let version = stored_version(&db).await;
        let before = twins(&working, 1).await;

        let failing =
            RecommenderService::new(db.clone(), EventBus::default(), Arc::new(Unavailable));
        assert!(rating_logged(&failing, 2).await.is_err(), "fold-in failed");
        assert!(failing.recompute_twins().await.is_err());
        fitted_hours_ago(&db, 2.0).await;
        assert!(failing.recompute_twins().await.is_err(), "refit failed");

        assert_eq!(stored_version(&db).await, version);
        assert_eq!(twins(&failing, 1).await, before);
        assert_eq!(store::take_dirty_users(&db).await.unwrap(), [user(2)]);
    }

    #[sqlx::test(
        migrations = "../../db/migrations",
        fixtures(path = "../tests/fixtures", scripts("users"))
    )]
    async fn a_user_without_ratings_leaves_every_list(db: PgPool) {
        let ratings = Live::new(four_users());
        let service = service(&db, &ratings);
        service.recompute_twins().await.unwrap();
        assert!(ids(&twins(&service, 4).await).contains(&user(3)));

        ratings.set(user(3), None);
        rating_logged(&service, 3).await.unwrap();

        assert!(twins(&service, 3).await.is_empty());
        for n in [1, 2, 4] {
            assert!(
                !ids(&twins(&service, n).await).contains(&user(3)),
                "user {n}"
            );
        }
        let (_, saved) = store::model::load_model(&db).await.unwrap().unwrap();
        assert!(saved.users.iter().all(|v| v.user != user(3)));
    }

    /// After a restart (or on another instance) the stored model is used; nothing is refitted.
    #[sqlx::test(
        migrations = "../../db/migrations",
        fixtures(path = "../tests/fixtures", scripts("users"))
    )]
    async fn a_new_instance_answers_from_the_stored_model(db: PgPool) {
        let first = service(&db, &Live::new(four_users()));
        first.recompute_twins().await.unwrap();
        let expected = twins(&first, 1).await;

        let restarted =
            RecommenderService::new(db.clone(), EventBus::default(), Arc::new(Unavailable));
        assert_eq!(twins(&restarted, 1).await, expected);
        assert_eq!(restarted.recompute_twins().await.unwrap(), 0);
    }

    /// Risk 7: the same `RatingLogged` arriving twice marks the user once.
    ///
    /// Protects: FR-09.1, the kernel event rule (handlers are harmless when an event repeats).
    #[sqlx::test(
        migrations = "../../db/migrations",
        fixtures(path = "../tests/fixtures", scripts("users"))
    )]
    async fn only_rating_events_mark_a_user(db: PgPool) {
        let service = service(&db, &Live::new(four_users()));
        let other = DomainEvent::UserSuspended { user: user(1) };
        service.handle_event(&other).await.unwrap();
        assert!(store::take_dirty_users(&db).await.unwrap().is_empty());

        rating_logged(&service, 1).await.unwrap();
        rating_logged(&service, 1).await.unwrap();
        assert_eq!(store::take_dirty_users(&db).await.unwrap(), [user(1)]);
    }

    /// Logs a rating while the job reads all ratings for a refit, as a real user could: the
    /// refit sees the old ratings, `ratings_of` already the new ones.
    struct RatesDuringRefit {
        db: PgPool,
        before: HashMap<UserId, Ratings>,
        after: HashMap<UserId, Ratings>,
        user: UserId,
    }

    #[async_trait]
    impl RatingsSource for RatesDuringRefit {
        async fn all_ratings(&self) -> Result<HashMap<UserId, Ratings>, AppError> {
            store::mark_dirty(&self.db, self.user).await.unwrap();
            Ok(self.before.clone())
        }

        async fn ratings_of(&self, users: &[UserId]) -> Result<HashMap<UserId, Ratings>, AppError> {
            self.after.ratings_of(users).await
        }
    }

    /// Risk 8: a rating logged during a refit is folded in on the new model right after it,
    /// never lost.
    ///
    /// Protects: FR-09.1 ("scores are refreshed after each run of the job").
    #[sqlx::test(
        migrations = "../../db/migrations",
        fixtures(path = "../tests/fixtures", scripts("users"))
    )]
    async fn a_rating_logged_during_a_refit_is_folded_in_after_it(db: PgPool) {
        let before = four_users();
        let mut after = before.clone();
        after.insert(user(1), rate(false, 0.0));
        let source = RatesDuringRefit {
            db: db.clone(),
            before: before.clone(),
            after: after.clone(),
            user: user(1),
        };
        let service = RecommenderService::new(db.clone(), EventBus::default(), Arc::new(source));

        assert_eq!(service.recompute_twins().await.unwrap(), 4 + 1);

        let model = TasteModel::fit(&before);
        let mut index = TwinIndex::from_model(&model);
        index.upsert(&model.fold_in(user(1), &after[&user(1)]).unwrap());
        assert_eq!(twins(&service, 1).await, index.twins(user(1), |_| false));
        assert_eq!(twins(&service, 1).await[0].user, user(3));
        assert!(store::take_dirty_users(&db).await.unwrap().is_empty());
    }

    /// A fold-in computed against a model that was replaced meanwhile (a refit on another
    /// instance) is refused by the store and done again on the new model, not lost.
    #[sqlx::test(
        migrations = "../../db/migrations",
        fixtures(path = "../tests/fixtures", scripts("users"))
    )]
    async fn a_fold_in_racing_a_refit_is_redone_on_the_new_model(db: PgPool) {
        let ratings = Live::new(four_users());
        let this = service(&db, &ratings);
        this.recompute_twins().await.unwrap();
        let old = this.engine_version().unwrap();

        // Another instance refits on changed ratings; this one still holds the old model.
        let mut changed = four_users();
        changed.insert(user(2), rate(true, 1.0));
        let other = service(&db, &Live::new(changed));
        other.refit().await.unwrap();
        let new = stored_version(&db).await.unwrap();
        assert!(new > old);

        ratings.set(user(4), Some(rate(true, 0.0)));
        rating_logged(&this, 4).await.unwrap();

        assert_eq!(this.engine_version(), Some(new));
        let (_, saved) = store::model::load_model(&db).await.unwrap().unwrap();
        let expected = FilmSpace::from_saved(&saved)
            .fold_in(user(4), &rate(true, 0.0))
            .unwrap();
        assert!(saved.users.contains(&expected));
        assert_eq!(twins(&this, 1).await[0].user, user(4));
    }

    /// Ratings that make the test wait while a refit reads them.
    struct Gated {
        ratings: HashMap<UserId, Ratings>,
        reading: Arc<Notify>,
        release: Arc<Notify>,
    }

    #[async_trait]
    impl RatingsSource for Gated {
        async fn all_ratings(&self) -> Result<HashMap<UserId, Ratings>, AppError> {
            self.reading.notify_one();
            self.release.notified().await;
            Ok(self.ratings.clone())
        }

        async fn ratings_of(&self, users: &[UserId]) -> Result<HashMap<UserId, Ratings>, AppError> {
            self.ratings.ratings_of(users).await
        }
    }

    /// Risk 13: during a refit every list is answered whole from the old model; the new model
    /// replaces it at once. (Before part 6 lists were rewritten row by row in the store.)
    #[sqlx::test(
        migrations = "../../db/migrations",
        fixtures(path = "../tests/fixtures", scripts("users"))
    )]
    async fn lists_are_answered_whole_from_the_old_model_during_a_refit(db: PgPool) {
        let first = service(&db, &Live::new(four_users()));
        first.recompute_twins().await.unwrap();
        let before = twins(&first, 1).await;
        let old = stored_version(&db).await.unwrap();

        let (reading, release) = (Arc::new(Notify::new()), Arc::new(Notify::new()));
        let mut changed = four_users();
        changed.insert(user(2), rate(false, 0.0));
        let gated = Gated {
            ratings: changed,
            reading: reading.clone(),
            release: release.clone(),
        };
        let service = RecommenderService::new(db.clone(), EventBus::default(), Arc::new(gated));
        service.ensure_engine().await.unwrap();
        store::mark_dirty(&db, user(2)).await.unwrap();
        fitted_hours_ago(&db, 2.0).await;

        let running = tokio::spawn({
            let service = service.clone();
            async move { service.recompute_twins().await }
        });
        reading.notified().await;
        assert_eq!(twins(&service, 1).await, before, "old model, whole list");
        release.notify_one();
        running.await.unwrap().unwrap();

        assert!(service.engine_version().unwrap() > old);
        // User 2 now has the opposite taste, so they are no twin of user 1 in the new model.
        assert!(
            !ids(&twins(&service, 1).await).contains(&user(2)),
            "new model"
        );
    }
}
