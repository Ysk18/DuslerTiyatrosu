//! E-mail verification and resend (identity auth spec §6; SEC-30, SEC-66, SEC-69, NFR-37).

mod common;

use std::sync::Arc;

use common::*;
use identity::{
    mail::MemoryMailer,
    testing::{FixedClock, link_token, service_with_mailer, test_service},
};
use kernel::AppError;
use sqlx::PgPool;

#[sqlx::test(migrations = "../../db/migrations")]
async fn valid_link_verifies_once(db: PgPool) {
    let (svc, mailer) = test_service(db.clone());
    register(&svc, "ada@solaris.test", "ada").await;
    let token = link_token(&mailer.last_to("ada@solaris.test").unwrap());

    svc.verify_email(&token).await.unwrap();
    assert!(is_verified(&db, "ada@solaris.test").await);
    assert!(matches!(
        svc.verify_email(&token).await,
        Err(AppError::Validation(_))
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn unknown_link_is_rejected(db: PgPool) {
    let (svc, _) = test_service(db);
    assert!(matches!(
        svc.verify_email("nope").await,
        Err(AppError::Validation(_))
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn expired_link_is_rejected(db: PgPool) {
    let (svc, mailer) = test_service(db.clone());
    let clock = FixedClock::default();
    let svc = svc.with_clock(Arc::new(clock.clone()));
    register(&svc, "ada@solaris.test", "ada").await;
    let token = link_token(&mailer.last_to("ada@solaris.test").unwrap());

    clock.advance(24 * 60 * 60 + 1);
    assert!(matches!(
        svc.verify_email(&token).await,
        Err(AppError::Validation(_))
    ));
    assert!(!is_verified(&db, "ada@solaris.test").await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn resend_for_unknown_email_is_ok_and_sends_nothing(db: PgPool) {
    let (svc, mailer) = test_service(db);
    svc.resend_verification("nobody@solaris.test", ip(1))
        .await
        .unwrap();
    assert!(mailer.sent().is_empty());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn resend_for_a_verified_account_sends_nothing(db: PgPool) {
    let (svc, mailer) = test_service(db.clone());
    identity::testing::register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD)
        .await;
    let before = mailer.sent().len();
    svc.resend_verification("ada@solaris.test", ip(1))
        .await
        .unwrap();
    assert_eq!(mailer.sent().len(), before);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn resend_invalidates_older_links(db: PgPool) {
    let (svc, mailer) = test_service(db.clone());
    register(&svc, "ada@solaris.test", "ada").await;
    let old = link_token(&mailer.last_to("ada@solaris.test").unwrap());

    svc.resend_verification("ADA@solaris.test", ip(1))
        .await
        .unwrap();
    let new = link_token(&mailer.last_to("ada@solaris.test").unwrap());

    assert_ne!(old, new);
    assert!(svc.verify_email(&old).await.is_err());
    svc.verify_email(&new).await.unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn resend_over_the_limit_is_silent(db: PgPool) {
    let (svc, mailer) = test_service(db.clone());
    register(&svc, "ada@solaris.test", "ada").await;
    let before = mailer.sent().len();
    for n in 0..4u8 {
        svc.resend_verification("ada@solaris.test", ip(20 + n))
            .await
            .unwrap();
    }
    // The registration's own verification mail spent the first of the three (SR-32).
    assert_eq!(mailer.sent().len() - before, 2);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn resend_over_the_ip_limit_is_rate_limited(db: PgPool) {
    // SR-07 (#260): 30 an hour per IP, answered with `429`; the per-e-mail budget stays silent.
    let (svc, mailer) = test_service(db.clone());
    register(&svc, "ada@solaris.test", "ada").await;
    let before = mailer.sent().len();
    for n in 0..30 {
        svc.resend_verification(&format!("nobody{n}@solaris.test"), ip(7))
            .await
            .unwrap();
    }
    let result = svc.resend_verification("ada@solaris.test", ip(7)).await;
    assert!(
        matches!(result, Err(AppError::RateLimited { .. })),
        "{result:?}"
    );
    assert_eq!(mailer.sent().len(), before);
    svc.resend_verification("ada@solaris.test", ip(8))
        .await
        .unwrap();
    assert_eq!(mailer.sent().len(), before + 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn malformed_email_on_resend_is_validation(db: PgPool) {
    let (svc, _) = test_service(db);
    let result = svc.resend_verification("not-an-email", ip(1)).await;
    assert!(matches!(result, Err(AppError::Validation(_))));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn resend_works_after_the_mail_service_is_back(db: PgPool) {
    let mailer = Arc::new(MemoryMailer::default());
    let svc = service_with_mailer(db.clone(), mailer.clone());
    mailer.set_down(true);
    register(&svc, "ada@solaris.test", "ada").await;
    assert!(mailer.sent().is_empty());

    mailer.set_down(false);
    svc.resend_verification("ada@solaris.test", ip(1))
        .await
        .unwrap();
    let token = link_token(&mailer.last_to("ada@solaris.test").unwrap());
    svc.verify_email(&token).await.unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn verify_racing_deletion_never_fails_internally(db: PgPool) {
    // Review: verify locked the token, then the user; deleting a pending account (register
    // replacing it, the clean-up job) locks the user, then cascades to the tokens.
    let (svc, mailer) = test_service(db.clone());
    register(&svc, "ada@solaris.test", "ada").await;
    let token = link_token(&mailer.last_to("ada@solaris.test").unwrap());
    let id = user_id(&db, "ada@solaris.test").await;
    let mut deletion = db.begin().await.unwrap();
    sqlx::query("SELECT 1 FROM identity.users WHERE id = $1 FOR UPDATE")
        .bind(id)
        .execute(&mut *deletion)
        .await
        .unwrap();
    let verify = tokio::spawn({
        let svc = svc.clone();
        async move { svc.verify_email(&token).await }
    });
    wait_for_lock_waiters(&db, 1).await;
    let deleted = sqlx::query("DELETE FROM identity.users WHERE id = $1")
        .bind(id)
        .execute(&mut *deletion)
        .await;
    assert!(deleted.is_ok(), "{deleted:?}");
    deletion.commit().await.unwrap();

    let result = verify.await.unwrap();
    assert!(matches!(result, Err(AppError::Validation(_))), "{result:?}");
}
