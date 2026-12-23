//! The 30-day cooling-off after an account deletion (SR-29, #282, ADR 0036): the deleted
//! account's e-mail address and username cannot be taken again for 30 days. Only hashes and the
//! deletion time are kept.

mod common;

use std::sync::Arc;

use common::*;
use identity::{
    DeleteAccountInput, IdentityService, UsernameAvailability, UsernameProblem, jobs,
    mail::MemoryMailer,
    testing::{
        FixedClock, google_sign_in, google_test_service, log_in, register_and_verify, test_service,
    },
};
use kernel::AppError;
use sqlx::PgPool;

const DAY: i64 = 24 * 60 * 60;

fn with_password() -> DeleteAccountInput {
    DeleteAccountInput {
        password: Some(PASSWORD.to_owned()),
        google_id_token: None,
    }
}

/// Ada registers, then deletes her account.
async fn deleted_ada(svc: &IdentityService, mailer: &MemoryMailer, email: &str) {
    register_and_verify(svc, mailer, email, "ada", PASSWORD).await;
    let actor = log_in(svc, email, PASSWORD).await;
    svc.delete_account(&actor, with_password()).await.unwrap();
}

async fn with_clock(db: &PgPool) -> (IdentityService, Arc<MemoryMailer>, FixedClock) {
    let (svc, mailer) = test_service(db.clone());
    let clock = FixedClock::default();
    let svc = svc.with_clock(Arc::new(clock.clone()));
    (svc, mailer, clock)
}

fn taken() -> UsernameAvailability {
    UsernameAvailability {
        available: false,
        reason: Some(UsernameProblem::Taken),
    }
}

async fn tombstones(db: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM identity.deletion_tombstones")
        .fetch_one(db)
        .await
        .unwrap()
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn registering_a_deleted_address_within_30_days_answers_as_usual_and_creates_nothing(
    db: PgPool,
) {
    let (svc, mailer, clock) = with_clock(&db).await;
    deleted_ada(&svc, &mailer, "ada@solaris.test").await;
    let sent = mailer.sent().len();
    clock.advance(29 * DAY);

    // Any case of the address: the same `Ok` as for an address that has an account.
    svc.register(input("Ada@Solaris.TEST", "lovelace"))
        .await
        .unwrap();

    assert_eq!(
        user_count(&db).await,
        0,
        "no account, not even a pending one"
    );
    assert_eq!(
        mailer.sent().len(),
        sent,
        "no verification link (and no \"you already have an account\" mail: there is none)"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_deleted_username_stays_taken_for_30_days(db: PgPool) {
    let (svc, mailer, clock) = with_clock(&db).await;
    deleted_ada(&svc, &mailer, "ada@solaris.test").await;
    clock.advance(29 * DAY);

    assert_eq!(
        svc.username_available(None, "ADA", ip(2)).await.unwrap(),
        taken()
    );
    assert!(matches!(
        svc.register(input("grace@solaris.test", "ada")).await,
        Err(AppError::Conflict(_))
    ));

    register_and_verify(&svc, &mailer, "grace@solaris.test", "grace", PASSWORD).await;
    let grace = log_in(&svc, "grace@solaris.test", PASSWORD).await;
    assert_eq!(
        svc.username_available(Some(&grace), "ada", ip(2))
            .await
            .unwrap(),
        taken()
    );
    assert!(matches!(
        svc.change_username(&grace, "Ada").await,
        Err(AppError::Conflict(_))
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn after_30_days_the_address_and_the_username_are_free_again(db: PgPool) {
    let (svc, mailer, clock) = with_clock(&db).await;
    deleted_ada(&svc, &mailer, "ada@solaris.test").await;
    clock.advance(30 * DAY + 1);

    assert_eq!(
        svc.username_available(None, "ada", ip(2)).await.unwrap(),
        UsernameAvailability {
            available: true,
            reason: None
        }
    );
    register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_clean_up_deletes_tombstones_older_than_30_days(db: PgPool) {
    let (svc, mailer, clock) = with_clock(&db).await;
    deleted_ada(&svc, &mailer, "ada@solaris.test").await;
    assert_eq!(tombstones(&db).await, 1);

    clock.advance(29 * DAY);
    jobs::cleanup(&svc).await.unwrap();
    assert_eq!(tombstones(&db).await, 1, "still cooling off");

    clock.advance(DAY + 1);
    jobs::cleanup(&svc).await.unwrap();
    assert_eq!(tombstones(&db).await, 0);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_tombstone_keeps_only_hashes_and_the_time(db: PgPool) {
    let (svc, mailer, _) = with_clock(&db).await;
    deleted_ada(&svc, &mailer, "ada@solaris.test").await;

    let mut columns: Vec<String> = sqlx::query_scalar(
        "SELECT column_name::text FROM information_schema.columns
          WHERE table_schema = 'identity' AND table_name = 'deletion_tombstones'",
    )
    .fetch_all(&db)
    .await
    .unwrap();
    columns.sort();
    assert_eq!(columns, ["deleted_at", "email_hash", "id", "username_hash"]);
    let plain: bool = sqlx::query_scalar(
        "SELECT bool_or(position(convert_to('ada', 'UTF8') IN email_hash) > 0
                     OR position(convert_to('ada', 'UTF8') IN username_hash) > 0)
           FROM identity.deletion_tombstones",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert!(!plain, "no plain e-mail or username");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_google_sign_up_with_a_deleted_address_is_refused(db: PgPool) {
    let (svc, mailer, keys) = google_test_service(db.clone());
    deleted_ada(&svc, &mailer, "ada@gmail.com").await;

    assert!(matches!(
        google_sign_in(&svc, &keys, "google-ada", "ada@gmail.com").await,
        Err(AppError::Conflict(_))
    ));
    assert_eq!(user_count(&db).await, 0);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_google_sign_up_does_not_take_a_deleted_username(db: PgPool) {
    let (svc, mailer, keys) = google_test_service(db.clone());
    deleted_ada(&svc, &mailer, "ada@solaris.test").await;

    // Google sign-ups get a neutral generated name (SR-28), never the deleted "ada"; a held
    // generated name is skipped (`service::google` tests).
    let signed_in = google_sign_in(&svc, &keys, "google-new", "ada@gmail.com")
        .await
        .unwrap();

    assert!(signed_in.created);
    assert_ne!(signed_in.tokens.user.username, "ada");
    assert!(signed_in.tokens.user.username.starts_with("cinema_"));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_rename_committed_while_the_deletion_waits_is_the_name_held(db: PgPool) {
    // The deletion reads the user, checks the password, then waits for the row lock. A rename
    // that commits meanwhile is the name the tombstone holds, not the one read first (#435
    // review).
    let (svc, mailer, _) = with_clock(&db).await;
    register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    let actor = log_in(&svc, "ada@solaris.test", PASSWORD).await;
    let mut rename = db.begin().await.unwrap();
    sqlx::query("UPDATE identity.users SET username = 'lovelace' WHERE username = 'ada'")
        .execute(&mut *rename)
        .await
        .unwrap();

    let deletion = tokio::spawn({
        let svc = svc.clone();
        async move { svc.delete_account(&actor, with_password()).await }
    });
    wait_for_lock_waiters(&db, 1).await;
    rename.commit().await.unwrap();
    deletion.await.unwrap().unwrap();

    assert_eq!(
        svc.username_available(None, "lovelace", ip(2))
            .await
            .unwrap(),
        taken()
    );
    assert!(
        svc.username_available(None, "ada", ip(2))
            .await
            .unwrap()
            .available
    );
}
