//! Account deletion (identity auth spec §6.1, FR-01.19, ADR 0020; SEC-ID-02, SEC-ID-03,
//! SEC-ID-04, SEC-ID-09).

mod common;

use common::*;
use identity::{
    DeleteAccountInput,
    testing::{log_in, register_and_verify, subscribe, test_service},
};
use kernel::{AppError, DomainEvent, UserId};
use sqlx::PgPool;

fn with_password(password: &str) -> DeleteAccountInput {
    DeleteAccountInput {
        password: Some(password.to_owned()),
        username: None,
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
async fn delete_removes_the_user_and_frees_email_and_username(db: PgPool) {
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
    register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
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
            username: Some("ada".into()),
        },
        DeleteAccountInput {
            password: None,
            username: None,
        },
    ] {
        let result = svc.delete_account(&actor, input).await;
        assert!(matches!(result, Err(AppError::Validation(_))), "{result:?}");
    }
    assert_eq!(user_count(&db).await, 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn google_only_account_confirms_with_its_username(db: PgPool) {
    let (svc, mailer) = test_service(db.clone());
    let id = register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    let actor = log_in(&svc, "ada@solaris.test", PASSWORD).await;
    sqlx::query("UPDATE identity.users SET password_hash = NULL WHERE id = $1")
        .bind(id.0)
        .execute(&db)
        .await
        .unwrap();

    let wrong = DeleteAccountInput {
        password: None,
        username: Some("baran".into()),
    };
    assert!(matches!(
        svc.delete_account(&actor, wrong).await,
        Err(AppError::Validation(_))
    ));
    let right = DeleteAccountInput {
        password: None,
        username: Some("ADA".into()),
    };
    svc.delete_account(&actor, right).await.unwrap();
    assert_eq!(user_count(&db).await, 0);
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
