//! Registration (identity auth spec §6, FR-01.1; SEC-30, SEC-32, SEC-69, SEC-ID-06, SEC-ID-07).

mod common;

use std::sync::Arc;

use common::*;
use identity::{
    RegisterInput,
    mail::MemoryMailer,
    testing::{link_token, register_and_verify, service_with_mailer, test_service},
};
use kernel::AppError;
use sqlx::PgPool;

#[sqlx::test(migrations = "../../db/migrations")]
async fn register_creates_an_unverified_user_and_sends_a_link(db: PgPool) {
    let (svc, mailer) = test_service(db.clone());
    register(&svc, "ada@solaris.test", "ada").await;

    assert_eq!(user_count(&db).await, 1);
    assert!(!is_verified(&db, "ada@solaris.test").await);
    let mail = mailer.last_to("ada@solaris.test").unwrap();
    assert_eq!(mail.template, "verify");
    assert!(
        mail.text
            .contains("http://localhost:8080/verify-email#token=")
    );
    assert_eq!(link_token(&mail).len(), 43);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn register_with_a_verified_email_sends_a_notice_and_creates_nothing(db: PgPool) {
    let (svc, mailer) = test_service(db.clone());
    register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;

    svc.register(input("ada@solaris.test", "someone_else"))
        .await
        .unwrap();

    assert_eq!(user_count(&db).await, 1);
    let mail = mailer.last_to("ada@solaris.test").unwrap();
    assert_eq!(mail.template, "attempt");
    assert!(mail.text.contains("http://localhost:8080/login"));
    assert!(mail.text.contains("http://localhost:8080/forgot-password"));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn attempt_notices_share_the_resend_budget(db: PgPool) {
    let (svc, mailer) = test_service(db.clone());
    // The verification mail of the registration spent the first of the three (SR-32).
    register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    for n in 0..4u8 {
        let mut input = input("ada@solaris.test", &format!("other_{n}"));
        input.ip = ip(10 + n);
        svc.register(input).await.unwrap();
    }
    let attempts = mailer
        .sent()
        .iter()
        .filter(|m| m.template == "attempt")
        .count();
    assert_eq!(attempts, 2);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn verification_mails_from_register_share_the_resend_budget(db: PgPool) {
    // SR-32 (#285): registering a pending or unknown address again and again sent a
    // verification mail every time; it now spends the address's resend budget (SEC-ID-06).
    let (svc, mailer) = test_service(db.clone());
    for n in 0..5u8 {
        let mut input = input("ada@solaris.test", "ada");
        input.ip = ip(10 + n);
        svc.register(input).await.unwrap();
    }
    let verifications = mailer
        .sent()
        .iter()
        .filter(|m| m.template == "verify")
        .count();
    assert_eq!(verifications, 3);
    // A resend within the hour finds the budget spent too.
    svc.resend_verification("ada@solaris.test", ip(40))
        .await
        .unwrap();
    assert_eq!(mailer.sent().len(), 3);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn register_with_a_pending_email_replaces_the_pending_account(db: PgPool) {
    let (svc, mailer) = test_service(db.clone());
    register(&svc, "ada@solaris.test", "ada").await;
    let old = link_token(&mailer.last_to("ada@solaris.test").unwrap());

    register(&svc, "ada@solaris.test", "ada_two").await;
    let new = link_token(&mailer.last_to("ada@solaris.test").unwrap());

    assert_eq!(user_count(&db).await, 1);
    assert!(matches!(
        svc.verify_email(verify(&old)).await,
        Err(AppError::Validation(_))
    ));
    svc.verify_email(verify(&new)).await.unwrap();
    let username: String = sqlx::query_scalar(
        "SELECT username::text FROM identity.users WHERE email = 'ada@solaris.test'",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(username, "ada_two");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn pending_account_username_is_free_for_its_replacement(db: PgPool) {
    let (svc, _) = test_service(db.clone());
    register(&svc, "ada@solaris.test", "ada").await;
    register(&svc, "ada@solaris.test", "ada").await;
    assert_eq!(user_count(&db).await, 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn register_with_a_taken_username_is_conflict(db: PgPool) {
    let (svc, _) = test_service(db.clone());
    register(&svc, "ada@solaris.test", "ada").await;
    let result = svc.register(input("baran@solaris.test", "ADA")).await;
    assert!(matches!(result, Err(AppError::Conflict(_))), "{result:?}");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn taken_username_is_conflict_whatever_the_email(db: PgPool) {
    // A verified e-mail must not turn the 409 into a 202: that would reveal the account.
    let (svc, mailer) = test_service(db.clone());
    register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    for email in ["ada@solaris.test", "nobody@solaris.test"] {
        let result = svc.register(input(email, "ada")).await;
        assert!(
            matches!(result, Err(AppError::Conflict(_))),
            "{email}: {result:?}"
        );
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn register_with_different_case_hits_the_same_account(db: PgPool) {
    let (svc, mailer) = test_service(db.clone());
    register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    svc.register(input(" Ada@Solaris.TEST ", "other"))
        .await
        .unwrap();
    assert_eq!(user_count(&db).await, 1);
    assert_eq!(
        mailer.last_to("ada@solaris.test").unwrap().template,
        "attempt"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn weak_password_is_validation(db: PgPool) {
    let (svc, _) = test_service(db.clone());
    let mut input = input("ada@solaris.test", "ada");
    input.password = "password123".to_owned();
    assert!(matches!(
        svc.register(input).await,
        Err(AppError::Validation(_))
    ));
    assert_eq!(user_count(&db).await, 0);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn malformed_input_is_validation(db: PgPool) {
    let (svc, _) = test_service(db.clone());
    for (email, username) in [("not-an-email", "ada"), ("ada@solaris.test", "a-b")] {
        let result = svc.register(input(email, username)).await;
        assert!(
            matches!(result, Err(AppError::Validation(_))),
            "{email} {username}"
        );
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn thirty_first_registration_per_hour_from_one_ip_is_rate_limited(db: PgPool) {
    // SR-07 (#260): a classroom behind one address can sign up; the address budgets limit mail.
    let (svc, _) = test_service(db.clone());
    for n in 0..30 {
        register(&svc, &format!("u{n}@solaris.test"), &format!("user_{n}")).await;
    }
    let result = svc.register(input("u30@solaris.test", "user_30")).await;
    assert!(
        matches!(result, Err(AppError::RateLimited { .. })),
        "{result:?}"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn registrations_from_one_ipv6_64_share_one_budget(db: PgPool) {
    // SR-35 (#288): one host owns its whole /64, so the per-IP rules count the /64, as the
    // global budget does; a single address per registration must not get a fresh budget.
    let (svc, _) = test_service(db.clone());
    let v6 = |host: u16| std::net::IpAddr::from([0x2001, 0xdb8, 1, 2, 0, 0, 0, host]);
    for n in 0..30u16 {
        let mut input = input(&format!("u{n}@solaris.test"), &format!("user_{n}"));
        input.ip = v6(n + 1);
        svc.register(input).await.unwrap();
    }
    let mut next = input("u30@solaris.test", "user_30");
    next.ip = v6(0xffff);
    let result = svc.register(next).await;
    assert!(
        matches!(result, Err(AppError::RateLimited { .. })),
        "{result:?}"
    );
    // The next /64 has its own budget.
    let mut other = input("u31@solaris.test", "user_31");
    other.ip = std::net::IpAddr::from([0x2001, 0xdb8, 1, 3, 0, 0, 0, 1]);
    svc.register(other).await.unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
#[tracing_test::traced_test]
async fn register_answers_202_when_the_mail_service_is_down(db: PgPool) {
    let mailer = Arc::new(MemoryMailer::default());
    mailer.set_down(true);
    let svc = service_with_mailer(db.clone(), mailer.clone());

    svc.register(RegisterInput {
        ..input("ada@solaris.test", "ada")
    })
    .await
    .unwrap();

    assert_eq!(user_count(&db).await, 1);
    assert!(logs_contain("mail not sent"));
    assert!(!logs_contain("token="));
    assert!(!logs_contain("ada@solaris.test"));
}

/// What the verify page sends: the link's token and the account's password (ADR 0037).
fn verify(token: &str) -> identity::VerifyEmailInput {
    identity::VerifyEmailInput {
        token: token.to_owned(),
        password: PASSWORD.to_owned(),
        ip: ip(1),
    }
}
