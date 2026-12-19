//! Username availability (BG-ID-01, W-AUTH-03, M-AUTH-02, W-ACCOUNT-01; SEC-ID-26).

mod common;

use common::*;
use identity::{
    UsernameAvailability, UsernameProblem,
    testing::{log_in, register_and_verify, test_service},
};
use kernel::AppError;
use sqlx::PgPool;

fn taken() -> UsernameAvailability {
    UsernameAvailability {
        available: false,
        reason: Some(UsernameProblem::Taken),
    }
}

fn free() -> UsernameAvailability {
    UsernameAvailability {
        available: true,
        reason: None,
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn free_name_is_available(db: PgPool) {
    let (svc, _) = test_service(db);
    assert_eq!(
        svc.username_available(None, "ada", ip(1)).await.unwrap(),
        free()
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn taken_name_is_taken_in_any_case(db: PgPool) {
    let (svc, mailer) = test_service(db);
    register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    assert_eq!(
        svc.username_available(None, "ADA", ip(1)).await.unwrap(),
        taken()
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn unverified_accounts_name_is_taken(db: PgPool) {
    let (svc, _) = test_service(db);
    svc.register(input("ada@solaris.test", "ada"))
        .await
        .unwrap();
    assert_eq!(
        svc.username_available(None, "ada", ip(1)).await.unwrap(),
        taken()
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn own_name_is_available_to_its_owner(db: PgPool) {
    let (svc, mailer) = test_service(db);
    register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    let ada = log_in(&svc, "ada@solaris.test", PASSWORD).await;
    assert_eq!(
        svc.username_available(Some(&ada), "Ada", ip(1))
            .await
            .unwrap(),
        free()
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn own_name_is_taken_for_others(db: PgPool) {
    let (svc, mailer) = test_service(db);
    register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    register_and_verify(&svc, &mailer, "bob@solaris.test", "bob", PASSWORD).await;
    let bob = log_in(&svc, "bob@solaris.test", PASSWORD).await;
    assert_eq!(
        svc.username_available(Some(&bob), "ada", ip(1))
            .await
            .unwrap(),
        taken()
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn reserved_and_invalid_answer_reasons_without_query(db: PgPool) {
    let (svc, _) = test_service(db.clone());
    // With the database closed, an answer proves no query ran.
    db.close().await;
    assert_eq!(
        svc.username_available(None, "admin", ip(1)).await.unwrap(),
        UsernameAvailability {
            available: false,
            reason: Some(UsernameProblem::Reserved),
        }
    );
    assert_eq!(
        svc.username_available(None, "a-b", ip(1)).await.unwrap(),
        UsernameAvailability {
            available: false,
            reason: Some(UsernameProblem::InvalidFormat),
        }
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn sixty_first_check_in_a_minute_is_rate_limited(db: PgPool) {
    let (svc, _) = test_service(db);
    for _ in 0..60 {
        svc.username_available(None, "a-b", ip(7)).await.unwrap();
    }
    assert!(matches!(
        svc.username_available(None, "a-b", ip(7)).await,
        Err(AppError::RateLimited { .. })
    ));
    // Another address has its own budget.
    svc.username_available(None, "a-b", ip(8)).await.unwrap();
}
