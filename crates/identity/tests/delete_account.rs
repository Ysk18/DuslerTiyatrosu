//! Account deletion (identity auth spec §6.1, FR-01.19, ADR 0020, ADR 0023; SEC-ID-02,
//! SEC-ID-03, SEC-ID-04, SEC-ID-09, SEC-ID-14).

mod common;

use common::*;
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};

use async_trait::async_trait;
use axum::response::IntoResponse;
use identity::{
    AccountDeletionStep, AfterCommit, DeleteAccountInput,
    testing::{
        GoogleTestKeys, google_sign_in, google_test_service, google_token, log_in,
        register_and_verify, subscribe, test_service,
    },
};
use kernel::{ActorResolver, AppError, DomainEvent, UserId};
use sqlx::{PgConnection, PgPool};

fn with_password(password: &str) -> DeleteAccountInput {
    DeleteAccountInput {
        password: Some(password.to_owned()),
        google_id_token: None,
    }
}

async fn count(db: &PgPool, sql: &str, user: uuid::Uuid) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(sql.to_owned()))
        .bind(user)
        .fetch_one(db)
        .await
        .unwrap()
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn delete_removes_the_user(db: PgPool) {
    let (svc, mailer) = test_service(db.clone());
    register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    let actor = log_in(&svc, "ada@solaris.test", PASSWORD).await;

    svc.delete_account(&actor, with_password(PASSWORD))
        .await
        .unwrap();

    assert_eq!(user_count(&db).await, 0);
    assert!(matches!(
        svc.login(login_input("ada@solaris.test", PASSWORD)).await,
        Err(AppError::Unauthorized)
    ));
    // The e-mail and username wait 30 days (SR-29, ADR 0036; `deletion_cooling_off.rs`).
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn delete_publishes_sessions_revoked_and_refresh_fails(db: PgPool) {
    let (svc, mailer) = test_service(db.clone());
    register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    let other = svc
        .login(login_input("ada@solaris.test", PASSWORD))
        .await
        .unwrap();
    let actor = log_in(&svc, "ada@solaris.test", PASSWORD).await;
    let mut events = subscribe(&svc);

    svc.delete_account(&actor, with_password(PASSWORD))
        .await
        .unwrap();

    match events.try_recv().unwrap() {
        DomainEvent::SessionsRevoked { user, sessions } => {
            assert_eq!(user, actor.id);
            assert!(sessions.contains(&actor.session) && sessions.contains(&other.session));
        }
        event => panic!("unexpected {event:?}"),
    }
    assert!(matches!(
        svc.refresh(&other.refresh_token, ip(1)).await,
        Err(AppError::Unauthorized)
    ));
    assert!(matches!(
        kernel::ActorResolver::resolve(&svc, &other.access_token).await,
        Err(AppError::Unauthorized)
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn wrong_password_is_validation_and_deletes_nothing(db: PgPool) {
    let (svc, mailer) = test_service(db.clone());
    register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    let actor = log_in(&svc, "ada@solaris.test", PASSWORD).await;
    for input in [
        with_password("wrong horse battery staple"),
        DeleteAccountInput {
            password: None,
            google_id_token: Some("a.google.token".into()),
        },
        DeleteAccountInput {
            password: None,
            google_id_token: None,
        },
    ] {
        let result = svc.delete_account(&actor, input).await;
        assert!(matches!(result, Err(AppError::Validation(_))), "{result:?}");
    }
    assert_eq!(user_count(&db).await, 1);
}

/// Spec §6.1 (auth-google): an account without a password confirms with a Google ID token of
/// its own linked Google account, issued at most 10 minutes ago. The username (public) is no
/// longer enough.
async fn google_only_account(
    db: &PgPool,
) -> (identity::IdentityService, GoogleTestKeys, kernel::Actor) {
    let (svc, _, keys) = google_test_service(db.clone());
    let signed_in = google_sign_in(&svc, &keys, "google-ece", "ece@gmail.com")
        .await
        .unwrap();
    let actor = svc.resolve(&signed_in.tokens.access_token).await.unwrap();
    (svc, keys, actor)
}

fn with_google(token: String) -> DeleteAccountInput {
    DeleteAccountInput {
        password: None,
        google_id_token: Some(token),
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn google_only_account_confirms_with_a_fresh_google_token(db: PgPool) {
    let (svc, keys, actor) = google_only_account(&db).await;
    svc.delete_account(
        &actor,
        with_google(google_token(&keys, "google-ece", "ece@gmail.test")),
    )
    .await
    .unwrap();
    assert_eq!(user_count(&db).await, 0);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn google_only_account_needs_a_google_token(db: PgPool) {
    let (svc, _, actor) = google_only_account(&db).await;
    for input in [
        DeleteAccountInput::default(),
        with_password(PASSWORD),
        with_google("not-a-token".to_owned()),
    ] {
        let result = svc.delete_account(&actor, input).await;
        assert!(matches!(result, Err(AppError::Validation(_))), "{result:?}");
    }
    assert_eq!(user_count(&db).await, 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn another_google_account_cannot_confirm(db: PgPool) {
    let (svc, keys, actor) = google_only_account(&db).await;
    let result = svc
        .delete_account(
            &actor,
            with_google(google_token(&keys, "someone-else", "x@gmail.test")),
        )
        .await;
    assert!(matches!(result, Err(AppError::Validation(_))), "{result:?}");
    assert_eq!(user_count(&db).await, 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_old_google_token_cannot_confirm(db: PgPool) {
    let (svc, keys, actor) = google_only_account(&db).await;
    // Still valid for Google (an hour), but not a fresh confirmation.
    let issued = time::OffsetDateTime::now_utc() - time::Duration::minutes(11);
    let old = keys.sign(&GoogleTestKeys::claims(
        "google-ece",
        "ece@gmail.test",
        issued,
    ));
    let result = svc.delete_account(&actor, with_google(old)).await;
    assert!(matches!(result, Err(AppError::Validation(_))), "{result:?}");
    assert_eq!(user_count(&db).await, 1);
    let fresh = time::OffsetDateTime::now_utc() - time::Duration::minutes(9);
    let fresh = keys.sign(&GoogleTestKeys::claims(
        "google-ece",
        "ece@gmail.test",
        fresh,
    ));
    svc.delete_account(&actor, with_google(fresh))
        .await
        .unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_account_with_a_password_still_confirms_with_it(db: PgPool) {
    let (svc, mailer, keys) = google_test_service(db.clone());
    register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    let actor = log_in(&svc, "ada@solaris.test", PASSWORD).await;
    svc.link_google(&actor, &google_token(&keys, "google-ada", "ada@gmail.test"))
        .await
        .unwrap();
    let result = svc
        .delete_account(
            &actor,
            with_google(google_token(&keys, "google-ada", "ada@gmail.test")),
        )
        .await;
    assert!(matches!(result, Err(AppError::Validation(_))), "{result:?}");
    svc.delete_account(&actor, with_password(PASSWORD))
        .await
        .unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn admin_cannot_delete_their_account(db: PgPool) {
    let (svc, mailer) = test_service(db.clone());
    let id = register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    sqlx::query("UPDATE identity.users SET role = 'admin' WHERE id = $1")
        .bind(id.0)
        .execute(&db)
        .await
        .unwrap();
    let actor = log_in(&svc, "ada@solaris.test", PASSWORD).await;

    // Refused before the confirmation is even checked (UC-01.6 E2).
    let result = svc
        .delete_account(&actor, with_password("wrong horse battery staple"))
        .await;
    assert!(matches!(result, Err(AppError::Conflict(_))), "{result:?}");
    let result = svc.delete_account(&actor, with_password(PASSWORD)).await;
    assert!(matches!(result, Err(AppError::Conflict(_))));
    assert_eq!(user_count(&db).await, 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn sixth_attempt_in_15_minutes_is_rate_limited(db: PgPool) {
    let (svc, mailer) = test_service(db.clone());
    register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    let actor = log_in(&svc, "ada@solaris.test", PASSWORD).await;
    for _ in 0..5 {
        let _ = svc
            .delete_account(&actor, with_password("wrong horse battery staple"))
            .await;
    }
    let result = svc.delete_account(&actor, with_password(PASSWORD)).await;
    assert!(matches!(result, Err(AppError::RateLimited { .. })));
    assert_eq!(user_count(&db).await, 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn wrong_confirmations_of_another_session_do_not_block_deletion(db: PgPool) {
    // SR-01 (#254, ADR 0038): counted per session, so someone else's session cannot hold the
    // owner's way out at `429`.
    let (svc, mailer) = test_service(db.clone());
    register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    let ada = log_in(&svc, "ada@solaris.test", PASSWORD).await;
    let mallory = log_in(&svc, "ada@solaris.test", PASSWORD).await;
    for _ in 0..5 {
        let result = svc
            .delete_account(&mallory, with_password("wrong horse battery staple"))
            .await;
        assert!(matches!(result, Err(AppError::Validation(_))), "{result:?}");
    }
    let result = svc
        .delete_account(&mallory, with_password("wrong horse battery staple"))
        .await;
    assert!(
        matches!(result, Err(AppError::RateLimited { .. })),
        "{result:?}"
    );

    svc.delete_account(&ada, with_password(PASSWORD))
        .await
        .unwrap();
    assert_eq!(user_count(&db).await, 0);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn delete_cascades_to_sessions_tokens_and_suspensions(db: PgPool) {
    let (svc, mailer) = test_service(db.clone());
    let id = register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    let actor = log_in(&svc, "ada@solaris.test", PASSWORD).await;
    sqlx::query(
        "INSERT INTO identity.suspensions (id, user_id, reason, starts_at, ends_at)
         VALUES (gen_random_uuid(), $1, 'old', now() - interval '2 days', now() - interval '1 day')",
    )
    .bind(id.0)
    .execute(&db)
    .await
    .unwrap();

    svc.delete_account(&actor, with_password(PASSWORD))
        .await
        .unwrap();

    for sql in [
        "SELECT count(*) FROM identity.sessions WHERE user_id = $1",
        "SELECT count(*) FROM identity.email_tokens WHERE user_id = $1",
        "SELECT count(*) FROM identity.suspensions WHERE user_id = $1",
    ] {
        assert_eq!(count(&db, sql, id.0).await, 0, "{sql}");
    }
    let tokens: i64 = sqlx::query_scalar("SELECT count(*) FROM identity.refresh_tokens")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(tokens, 0);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn suspension_by_a_deleted_moderator_keeps_the_name(db: PgPool) {
    let (svc, mailer) = test_service(db.clone());
    let moderator = register_and_verify(&svc, &mailer, "mod@solaris.test", "moddy", PASSWORD).await;
    let target = register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    sqlx::query("UPDATE identity.users SET role = 'moderator' WHERE id = $1")
        .bind(moderator.0)
        .execute(&db)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO identity.suspensions (id, user_id, reason, suspended_by, suspended_by_name, ends_at)
         VALUES (gen_random_uuid(), $1, 'spam', $2, 'moddy', now() + interval '1 day')",
    )
    .bind(target.0)
    .bind(moderator.0)
    .execute(&db)
    .await
    .unwrap();
    let actor = log_in(&svc, "mod@solaris.test", PASSWORD).await;

    svc.delete_account(&actor, with_password(PASSWORD))
        .await
        .unwrap();

    let (by, name): (Option<uuid::Uuid>, Option<String>) = sqlx::query_as(
        "SELECT suspended_by, suspended_by_name FROM identity.suspensions WHERE user_id = $1",
    )
    .bind(target.0)
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!((by, name.as_deref()), (None, Some("moddy")));
    let _ = UserId(target.0);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn delete_with_an_account_already_gone_is_ok(db: PgPool) {
    // A second delete that arrives after the first finished: the account is gone, which is what
    // the caller asked for (idempotent 204, not a misleading error).
    let (svc, mailer) = test_service(db.clone());
    register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    let actor = log_in(&svc, "ada@solaris.test", PASSWORD).await;
    svc.delete_account(&actor, with_password(PASSWORD))
        .await
        .unwrap();
    svc.delete_account(&actor, with_password(PASSWORD))
        .await
        .unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn delete_waiting_on_a_concurrent_delete_is_ok(db: PgPool) {
    // #69: the loser of two concurrent deletes answered 409 with the Admin message.
    let (svc, mailer) = test_service(db.clone());
    let id = register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    let actor = log_in(&svc, "ada@solaris.test", PASSWORD).await;
    // The winner: deleted but not committed yet.
    let mut winner = db.begin().await.unwrap();
    sqlx::query("DELETE FROM identity.users WHERE id = $1")
        .bind(id.0)
        .execute(&mut *winner)
        .await
        .unwrap();

    let loser = tokio::spawn({
        let svc = svc.clone();
        async move { svc.delete_account(&actor, with_password(PASSWORD)).await }
    });
    wait_for_lock_waiters(&db, 1).await;
    winner.commit().await.unwrap();

    let result = loser.await.unwrap();
    assert!(result.is_ok(), "{result:?}");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn concurrent_deletes_both_answer_ok(db: PgPool) {
    let (svc, mailer) = test_service(db.clone());
    register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    let actor = log_in(&svc, "ada@solaris.test", PASSWORD).await;
    let (a, b) = tokio::join!(
        svc.delete_account(&actor, with_password(PASSWORD)),
        svc.delete_account(&actor, with_password(PASSWORD)),
    );
    assert!(a.is_ok() && b.is_ok(), "{a:?} {b:?}");
    assert_eq!(user_count(&db).await, 0);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn deletion_racing_refresh_never_fails_internally(db: PgPool) {
    // #69: deletion locked sessions then the user, refresh the token then the session; with the
    // cascade both waited for each other (deadlock → 500).
    let (svc, mailer) = test_service(db.clone());
    let id = register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    let phone = svc
        .login(login_input("ada@solaris.test", PASSWORD))
        .await
        .unwrap();
    let actor = log_in(&svc, "ada@solaris.test", PASSWORD).await;
    // Something else holds the user row (a share lock), so deletion parks after its first lock.
    let mut holder = db.begin().await.unwrap();
    sqlx::query("SELECT 1 FROM identity.users WHERE id = $1 FOR KEY SHARE")
        .bind(id.0)
        .execute(&mut *holder)
        .await
        .unwrap();

    let delete = tokio::spawn({
        let svc = svc.clone();
        async move { svc.delete_account(&actor, with_password(PASSWORD)).await }
    });
    wait_for_lock_waiters(&db, 1).await;
    let refresh = tokio::spawn({
        let svc = svc.clone();
        async move { svc.refresh(&phone.refresh_token, ip(1)).await }
    });
    // The refresh either finishes or parks too.
    for _ in 0..100 {
        if refresh.is_finished() {
            break;
        }
        let waiting: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM pg_stat_activity
              WHERE datname = current_database() AND wait_event_type = 'Lock'",
        )
        .fetch_one(&db)
        .await
        .unwrap();
        if waiting >= 2 {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    holder.commit().await.unwrap();

    let deleted = delete.await.unwrap();
    let refreshed = refresh.await.unwrap();
    assert!(deleted.is_ok(), "{deleted:?}");
    assert!(
        matches!(refreshed, Ok(_) | Err(AppError::Unauthorized)),
        "{:?}",
        refreshed.err()
    );
    assert_eq!(user_count(&db).await, 0);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn login_racing_deletion_is_unauthorized(db: PgPool) {
    // #69: a login that found the user before a deletion committed failed on the session FK (500).
    let (svc, mailer) = test_service(db.clone());
    let id = register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    let mut deletion = db.begin().await.unwrap();
    sqlx::query("DELETE FROM identity.users WHERE id = $1")
        .bind(id.0)
        .execute(&mut *deletion)
        .await
        .unwrap();

    let login = tokio::spawn({
        let svc = svc.clone();
        async move { svc.login(login_input("ada@solaris.test", PASSWORD)).await }
    });
    wait_for_lock_waiters(&db, 1).await;
    deletion.commit().await.unwrap();

    let result = login.await.unwrap();
    assert!(
        matches!(result, Err(AppError::Unauthorized)),
        "{:?}",
        result.map(|tokens| tokens.session)
    );
}

// Deletion steps of other areas (ADR 0023): run inside the deletion's transaction, before the
// `users` row goes; their after-commit work runs only once the deletion committed.

/// What the fake steps saw, in order.
#[derive(Clone, Default)]
struct Log(Arc<Mutex<Vec<String>>>);

impl Log {
    fn push(&self, entry: String) {
        self.0.lock().unwrap().push(entry);
    }

    fn entries(&self) -> Vec<String> {
        self.0.lock().unwrap().clone()
    }
}

/// A step that records the username it sees inside the transaction, can rename the user (a
/// write that must roll back), can fail, and records after commit how many rows the user has
/// left, read through another connection of the pool.
struct FakeStep {
    name: &'static str,
    log: Log,
    db: PgPool,
    rename: bool,
    fail: Arc<AtomicBool>,
}

impl FakeStep {
    fn new(name: &'static str, log: &Log, db: &PgPool) -> Self {
        Self {
            name,
            log: log.clone(),
            db: db.clone(),
            rename: false,
            fail: Arc::new(AtomicBool::new(false)),
        }
    }
}

#[async_trait]
impl AccountDeletionStep for FakeStep {
    fn name(&self) -> &'static str {
        self.name
    }

    async fn before_delete(
        &self,
        conn: &mut PgConnection,
        user: UserId,
    ) -> Result<AfterCommit, AppError> {
        let username: Option<String> =
            sqlx::query_scalar("SELECT username::text FROM identity.users WHERE id = $1")
                .bind(user.0)
                .fetch_optional(&mut *conn)
                .await?;
        self.log.push(format!(
            "{}: sees {}",
            self.name,
            username.as_deref().unwrap_or("nobody")
        ));
        if self.rename {
            sqlx::query("UPDATE identity.users SET username = 'renamed' WHERE id = $1")
                .bind(user.0)
                .execute(&mut *conn)
                .await?;
        }
        if self.fail.load(Ordering::SeqCst) {
            // Personal data in a step's error must not reach the log.
            return Err(AppError::internal(format!(
                "step failed for ada@solaris.test ({})",
                user.0
            )));
        }
        let (name, log, db) = (self.name, self.log.clone(), self.db.clone());
        Ok(AfterCommit::new(async move {
            let left: i64 = sqlx::query_scalar("SELECT count(*) FROM identity.users WHERE id = $1")
                .bind(user.0)
                .fetch_one(&db)
                .await
                .unwrap();
            log.push(format!("{name}: after commit, rows left {left}"));
        }))
    }
}

async fn ada_with_steps(
    db: &PgPool,
    steps: Vec<FakeStep>,
) -> (identity::IdentityService, kernel::Actor) {
    let (mut svc, mailer) = test_service(db.clone());
    for step in steps {
        svc = svc.with_deletion_step(Arc::new(step));
    }
    register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    let actor = log_in(&svc, "ada@solaris.test", PASSWORD).await;
    (svc, actor)
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_step_runs_before_the_row_goes_and_sees_the_user(db: PgPool) {
    let log = Log::default();
    let (svc, actor) = ada_with_steps(&db, vec![FakeStep::new("chat", &log, &db)]).await;

    svc.delete_account(&actor, with_password(PASSWORD))
        .await
        .unwrap();

    assert_eq!(log.entries()[0], "chat: sees ada");
    assert_eq!(user_count(&db).await, 0);
}

#[sqlx::test(migrations = "../../db/migrations")]
#[tracing_test::traced_test]
async fn a_failing_step_deletes_nothing_answers_500_and_logs_nothing_personal(db: PgPool) {
    let log = Log::default();
    let step = FakeStep::new("chat", &log, &db);
    step.fail.store(true, Ordering::SeqCst);
    let fail = step.fail.clone();
    let (svc, actor) = ada_with_steps(&db, vec![step]).await;
    let mut events = subscribe(&svc);

    let error = svc
        .delete_account(&actor, with_password(PASSWORD))
        .await
        .unwrap_err();

    assert!(matches!(error, AppError::Internal(_)), "{error:?}");
    assert_eq!(error.into_response().status(), 500);
    assert_eq!(user_count(&db).await, 1);
    assert!(events.try_recv().is_err(), "no SessionsRevoked");
    kernel::ActorResolver::resolve(
        &svc,
        &svc.login(login_input("ada@solaris.test", PASSWORD))
            .await
            .unwrap()
            .access_token,
    )
    .await
    .expect("the account and its sessions still work");
    assert!(logs_contain("account deletion step failed"));
    assert!(logs_contain("chat"), "the step is named");
    assert!(!logs_contain("ada@solaris.test"));
    assert!(!logs_contain(&actor.id.0.to_string()));

    // The user can try again once the step works.
    fail.store(false, Ordering::SeqCst);
    svc.delete_account(&actor, with_password(PASSWORD))
        .await
        .unwrap();
    assert_eq!(user_count(&db).await, 0);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_failing_step_rolls_back_the_writes_of_earlier_steps(db: PgPool) {
    let log = Log::default();
    let mut first = FakeStep::new("first", &log, &db);
    first.rename = true;
    let second = FakeStep::new("second", &log, &db);
    second.fail.store(true, Ordering::SeqCst);
    let (svc, actor) = ada_with_steps(&db, vec![first, second]).await;

    let result = svc.delete_account(&actor, with_password(PASSWORD)).await;

    assert!(matches!(result, Err(AppError::Internal(_))));
    assert_eq!(
        log.entries(),
        ["first: sees ada", "second: sees renamed"],
        "both ran in one transaction; no after-commit work ran"
    );
    assert_eq!(svc.me(&actor).await.unwrap().username, "ada");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn after_commit_work_runs_only_once_the_deletion_committed(db: PgPool) {
    let log = Log::default();
    let steps = vec![
        FakeStep::new("first", &log, &db),
        FakeStep::new("second", &log, &db),
    ];
    let (svc, actor) = ada_with_steps(&db, steps).await;
    let mut events = subscribe(&svc);

    svc.delete_account(&actor, with_password(PASSWORD))
        .await
        .unwrap();

    // Another connection already sees the row gone: the work ran after the commit, once, in
    // the order the steps were registered.
    assert_eq!(
        log.entries(),
        [
            "first: sees ada",
            "second: sees ada",
            "first: after commit, rows left 0",
            "second: after commit, rows left 0",
        ]
    );
    assert!(matches!(
        events.try_recv(),
        Ok(DomainEvent::SessionsRevoked { .. })
    ));
}

/// Runs `body` inside every commit that deletes a user: a deferred trigger fires in the `COMMIT`.
async fn in_deletion_commits(db: &PgPool, body: &str) {
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "CREATE FUNCTION in_commit() RETURNS trigger LANGUAGE plpgsql AS
           $$ BEGIN {body}; RETURN NULL; END $$;
         CREATE CONSTRAINT TRIGGER in_commit AFTER DELETE ON identity.users
           DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION in_commit();"
    )))
    .execute(db)
    .await
    .unwrap();
}

/// Waits until `done` answers true, for at most ten seconds.
async fn eventually(what: &str, mut done: impl AsyncFnMut() -> bool) {
    for _ in 0..1000 {
        if done().await {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    panic!("never happened: {what}");
}

/// SEC-CHAT-14: a request dropped while Postgres applies the commit (the client went away, or the
/// 30 s timeout) still closes the user's sockets and runs the steps' work.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_deletion_dropped_during_its_commit_still_tells_everyone(db: PgPool) {
    let log = Log::default();
    let (svc, actor) = ada_with_steps(&db, vec![FakeStep::new("chat", &log, &db)]).await;
    let mut events = subscribe(&svc);
    in_deletion_commits(&db, "PERFORM pg_sleep(1)").await;

    let commit_running = eventually("the commit is running", async || {
        sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM pg_stat_activity
                             WHERE datname = current_database() AND wait_event = 'PgSleep')",
        )
        .fetch_one(&db)
        .await
        .unwrap()
    });
    tokio::select! {
        _ = svc.delete_account(&actor, with_password(PASSWORD)) => {
            panic!("the request ended before its commit was applied")
        }
        () = commit_running => {}
    }

    eventually("the account is gone", async || user_count(&db).await == 0).await;
    eventually("the step's work ran", async || log.entries().len() == 2).await;
    assert_eq!(log.entries()[1], "chat: after commit, rows left 0");
    assert!(matches!(
        events.try_recv(),
        Ok(DomainEvent::SessionsRevoked { user, sessions })
            if user == actor.id && sessions.contains(&actor.session)
    ));
}

/// A failed commit may have been applied before its answer was lost, so the sockets close anyway;
/// the steps' work, which tells others that the user left, does not run.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_failed_commit_closes_the_sockets_and_runs_no_step_work(db: PgPool) {
    let log = Log::default();
    let (svc, actor) = ada_with_steps(&db, vec![FakeStep::new("chat", &log, &db)]).await;
    let mut events = subscribe(&svc);
    in_deletion_commits(&db, "RAISE EXCEPTION 'commit refused'").await;

    let deleted = svc.delete_account(&actor, with_password(PASSWORD)).await;

    assert!(matches!(deleted, Err(AppError::Internal(_))), "{deleted:?}");
    assert_eq!(user_count(&db).await, 1);
    assert_eq!(log.entries(), ["chat: sees ada"]);
    assert!(matches!(
        events.try_recv(),
        Ok(DomainEvent::SessionsRevoked { .. })
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn steps_do_not_run_when_the_deletion_is_refused(db: PgPool) {
    let log = Log::default();
    let (svc, actor) = ada_with_steps(&db, vec![FakeStep::new("chat", &log, &db)]).await;

    let wrong = svc
        .delete_account(&actor, with_password("wrong horse battery staple"))
        .await;
    assert!(matches!(wrong, Err(AppError::Validation(_))));
    identity::testing::set_role(&db, actor.id, kernel::Role::Admin).await;
    let admin = svc.delete_account(&actor, with_password(PASSWORD)).await;
    assert!(matches!(admin, Err(AppError::Conflict(_))));

    assert!(log.entries().is_empty(), "{:?}", log.entries());
    assert_eq!(user_count(&db).await, 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_step_reaches_clones_made_before_it_was_registered(db: PgPool) {
    // services/api builds identity first and hands clones to other services (moderation),
    // then registers chat's step: every clone must run it.
    let log = Log::default();
    let (svc, mailer) = test_service(db.clone());
    let held_elsewhere = svc.clone();
    let _svc = svc.with_deletion_step(Arc::new(FakeStep::new("chat", &log, &db)));
    register_and_verify(
        &held_elsewhere,
        &mailer,
        "ada@solaris.test",
        "ada",
        PASSWORD,
    )
    .await;
    let actor = log_in(&held_elsewhere, "ada@solaris.test", PASSWORD).await;

    held_elsewhere
        .delete_account(&actor, with_password(PASSWORD))
        .await
        .unwrap();

    assert_eq!(
        log.entries().first().map(String::as_str),
        Some("chat: sees ada")
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn google_only_account_asks_for_a_password_when_google_is_off(db: PgPool) {
    // Google sign-in turned off after the account was made: the account cannot confirm with
    // Google, so it is told to set a password (by e-mail) and confirm with that.
    let (_, keys, actor) = google_only_account(&db).await;
    let (without_google, _) = identity::testing::test_service(db.clone());
    let result = without_google
        .delete_account(
            &actor,
            with_google(google_token(&keys, "google-ece", "ece@gmail.test")),
        )
        .await;
    match result {
        Err(AppError::Validation(message)) => assert!(message.contains("password"), "{message}"),
        other => panic!("{other:?}"),
    }
    assert_eq!(user_count(&db).await, 1);
}
