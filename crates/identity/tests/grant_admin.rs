//! The operator's first-Admin command (identity auth spec §6.2, FR-04.9; SEC-ID-01).

mod common;

use common::*;
use identity::{
    GrantAdmin, Operator,
    testing::{register_and_verify, test_service},
};
use kernel::AppError;
use sqlx::PgPool;

async fn role(db: &PgPool, email: &str) -> String {
    sqlx::query_scalar("SELECT role::text FROM identity.users WHERE email = $1")
        .bind(email)
        .fetch_one(db)
        .await
        .unwrap()
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn grants_admin_to_a_verified_account(db: PgPool) {
    let (svc, mailer) = test_service(db.clone());
    register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    let outcome = Operator::new(db.clone())
        .grant_admin(" ADA@solaris.test ")
        .await
        .unwrap();
    assert_eq!(outcome, GrantAdmin::Granted);
    assert_eq!(role(&db, "ada@solaris.test").await, "admin");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn second_run_changes_nothing(db: PgPool) {
    let (svc, mailer) = test_service(db.clone());
    register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    let operator = Operator::new(db.clone());
    operator.grant_admin("ada@solaris.test").await.unwrap();
    assert_eq!(
        operator.grant_admin("ada@solaris.test").await.unwrap(),
        GrantAdmin::AlreadyAdmin
    );
    assert_eq!(role(&db, "ada@solaris.test").await, "admin");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn unknown_or_unverified_email_is_refused(db: PgPool) {
    let (svc, _) = test_service(db.clone());
    register(&svc, "pending@solaris.test", "pending").await;
    let operator = Operator::new(db.clone());
    assert!(matches!(
        operator.grant_admin("nobody@solaris.test").await,
        Err(AppError::NotFound)
    ));
    assert!(matches!(
        operator.grant_admin("pending@solaris.test").await,
        Err(AppError::Validation(_))
    ));
    assert_eq!(role(&db, "pending@solaris.test").await, "user");
    assert!(matches!(
        operator.grant_admin("not an email").await,
        Err(AppError::Validation(_))
    ));
}
