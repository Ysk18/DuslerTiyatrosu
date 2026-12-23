//! E-mail verification and resend (identity auth spec §6; SEC-30, SEC-66, SEC-69, NFR-37).
//! Verifying needs the link and the account's password, so whoever verifies holds both the
//! mailbox and the credential (ADR 0037, SR-04).

mod common;

use std::sync::Arc;

use common::*;
use identity::{
    VerifyEmailInput,
    mail::MemoryMailer,
    testing::{FixedClock, link_token, service_with_mailer, test_service},
};
use kernel::AppError;
use sqlx::PgPool;

/// What the verify page sends: the token and the account's password.
fn verify(token: &str) -> VerifyEmailInput {
    with_password(token, PASSWORD)
}

fn with_password(token: &str, password: &str) -> VerifyEmailInput {
    VerifyEmailInput {
        token: token.to_owned(),
        password: password.to_owned(),
        ip: ip(1),
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn valid_link_verifies_once(db: PgPool) {
    let (svc, mailer) = test_service(db.clone());
    register(&svc, "ada@solaris.test", "ada").await;
    let token = link_token(&mailer.last_to("ada@solaris.test").unwrap());

    svc.verify_email(verify(&token)).await.unwrap();
    assert!(is_verified(&db, "ada@solaris.test").await);
    assert!(matches!(
        svc.verify_email(verify(&token)).await,
        Err(AppError::Validation(_))
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn unknown_link_is_rejected(db: PgPool) {
    let (svc, _) = test_service(db);
    assert!(matches!(
        svc.verify_email(verify("nope")).await,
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
        svc.verify_email(verify(&token)).await,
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
    assert!(svc.verify_email(verify(&old)).await.is_err());
    svc.verify_email(verify(&new)).await.unwrap();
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
    svc.verify_email(verify(&token)).await.unwrap();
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
        async move { svc.verify_email(verify(&token)).await }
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

// --- the account's password with the link (ADR 0037, SR-04) ---

/// A wrong or empty password verifies nothing, says `Unauthorized` (login's answer), and the
/// link stays usable for the right one.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_wrong_password_does_not_verify_and_keeps_the_link(db: PgPool) {
    let (svc, mailer) = test_service(db.clone());
    register(&svc, "ada@solaris.test", "ada").await;
    let token = link_token(&mailer.last_to("ada@solaris.test").unwrap());

    for wrong in ["", "not the password at all"] {
        assert!(matches!(
            svc.verify_email(with_password(&token, wrong)).await,
            Err(AppError::Unauthorized)
        ));
    }
    assert!(!is_verified(&db, "ada@solaris.test").await);
    svc.verify_email(verify(&token)).await.unwrap();
    assert!(is_verified(&db, "ada@solaris.test").await);
}

/// Path A of SR-04: Mallory registers Ada's pending address again. The newest link in Ada's
/// inbox is Mallory's account, and Ada's password does not verify it.
#[sqlx::test(migrations = "../../db/migrations")]
async fn the_newest_link_of_someone_elses_registration_needs_their_password(db: PgPool) {
    let (svc, mailer) = test_service(db.clone());
    register(&svc, "ada@solaris.test", "ada").await;
    let mut mallory = input("ada@solaris.test", "mallory");
    mallory.password = "mallory's own long passphrase".to_owned();
    mallory.ip = ip(2);
    svc.register(mallory).await.unwrap();
    let token = link_token(&mailer.last_to("ada@solaris.test").unwrap());

    assert!(matches!(
        svc.verify_email(verify(&token)).await,
        Err(AppError::Unauthorized)
    ));
    assert!(!is_verified(&db, "ada@solaris.test").await);
}

/// Wrong passwords spend login's failure budget of the address (5 in 15 minutes), so the link
/// gives no extra guesses; over it even the right password waits.
#[sqlx::test(migrations = "../../db/migrations")]
async fn wrong_passwords_share_the_login_failure_budget(db: PgPool) {
    let (svc, mailer) = test_service(db.clone());
    register(&svc, "ada@solaris.test", "ada").await;
    let token = link_token(&mailer.last_to("ada@solaris.test").unwrap());
    for _ in 0..5 {
        assert!(matches!(
            svc.verify_email(with_password(&token, "wrong guess 123"))
                .await,
            Err(AppError::Unauthorized)
        ));
    }
    assert!(matches!(
        svc.verify_email(verify(&token)).await,
        Err(AppError::RateLimited { .. })
    ));
    assert!(matches!(
        svc.login(login_input("ada@solaris.test", PASSWORD)).await,
        Err(AppError::RateLimited { .. })
    ));
    assert!(!is_verified(&db, "ada@solaris.test").await);
}

/// The page shows whose account the link verifies before asking for the password: the username
/// and when it was created, nothing else, without using the link up.
#[sqlx::test(migrations = "../../db/migrations")]
async fn the_check_names_the_account_without_verifying(db: PgPool) {
    let (svc, mailer) = test_service(db.clone());
    register(&svc, "ada@solaris.test", "ada").await;
    let token = link_token(&mailer.last_to("ada@solaris.test").unwrap());
    let created: time::OffsetDateTime = sqlx::query_scalar(
        "SELECT created_at FROM identity.users WHERE email = 'ada@solaris.test'",
    )
    .fetch_one(&db)
    .await
    .unwrap();

    let link = svc.check_verify_link(&token, ip(1)).await.unwrap();
    assert_eq!(link.username, "ada");
    assert_eq!(link.created_at, created);
    assert!(!is_verified(&db, "ada@solaris.test").await);

    svc.verify_email(verify(&token)).await.unwrap();
    for token in [token.as_str(), "nope"] {
        assert!(matches!(
            svc.check_verify_link(token, ip(1)).await,
            Err(AppError::Validation(_))
        ));
    }
}

/// The check shares the per-IP budget of the other link checks (30 a minute).
#[sqlx::test(migrations = "../../db/migrations")]
async fn checks_are_rate_limited_per_ip(db: PgPool) {
    let (svc, _) = test_service(db);
    for _ in 0..30 {
        assert!(matches!(
            svc.check_verify_link("nope", ip(9)).await,
            Err(AppError::Validation(_))
        ));
    }
    assert!(matches!(
        svc.check_verify_link("nope", ip(9)).await,
        Err(AppError::RateLimited { .. })
    ));
}
