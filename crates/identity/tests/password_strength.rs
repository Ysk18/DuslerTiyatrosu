//! Password strength preview (BG-ID-02, W-AUTH-03, W-AUTH-08, W-ACCOUNT-01; SEC-ID-27).

mod common;

use common::*;
use identity::{PasswordStrengthInput, testing::test_service};
use kernel::AppError;
use sqlx::PgPool;

fn input(password: &str) -> PasswordStrengthInput {
    PasswordStrengthInput {
        password: password.to_owned(),
        email: Some("ada@solaris.test".to_owned()),
        username: Some("ada".to_owned()),
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn strong_password_is_ok_and_weak_has_a_reason(db: PgPool) {
    let (svc, _) = test_service(db);
    let strong = svc.password_strength(input(PASSWORD), ip(1)).await.unwrap();
    assert!(strong.ok);
    assert!(strong.score >= 3);
    assert_eq!(strong.reason, None);
    let short = svc.password_strength(input("short"), ip(1)).await.unwrap();
    assert!(!short.ok);
    assert_eq!(short.reason.as_deref(), Some("use at least 10 characters"));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn too_long_hints_are_validation(db: PgPool) {
    let (svc, _) = test_service(db);
    let mut long_email = input(PASSWORD);
    long_email.email = Some(format!("{}@solaris.test", "a".repeat(250)));
    assert!(matches!(
        svc.password_strength(long_email, ip(1)).await,
        Err(AppError::Validation(_))
    ));
    let mut long_name = input(PASSWORD);
    long_name.username = Some("a".repeat(31));
    assert!(matches!(
        svc.password_strength(long_name, ip(1)).await,
        Err(AppError::Validation(_))
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn sixty_first_request_is_rate_limited(db: PgPool) {
    let (svc, _) = test_service(db);
    for _ in 0..60 {
        svc.password_strength(input("short"), ip(7)).await.unwrap();
    }
    assert!(matches!(
        svc.password_strength(input("short"), ip(7)).await,
        Err(AppError::RateLimited { .. })
    ));
}
