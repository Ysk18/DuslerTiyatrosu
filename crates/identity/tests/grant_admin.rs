//! The operator's first-Admin command (identity auth spec §6.2, FR-04.9; SEC-ID-01).

mod common;

use common::*;
use identity::{
    GrantAdmin, Operator,
    testing::{self, register_and_verify, test_service},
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

type AuditRow = (String, String, Option<uuid::Uuid>, Option<String>);

/// The `role_changes` rows of the account, oldest first.
async fn audit(db: &PgPool, email: &str) -> Vec<AuditRow> {
    sqlx::query_as(
        "SELECT c.old_role::text, c.new_role::text, c.changed_by, c.changed_by_name
           FROM identity.role_changes c JOIN identity.users u ON u.id = c.user_id
          WHERE u.email = $1 ORDER BY c.changed_at, c.id",
    )
    .bind(email)
    .fetch_all(db)
    .await
    .unwrap()
}

fn operator_row() -> AuditRow {
    ("user".into(), "admin".into(), None, None)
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
    // FR-04.5: the change is in the user's history, with no Admin: the operator made it.
    assert_eq!(audit(&db, "ada@solaris.test").await, vec![operator_row()]);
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
    assert_eq!(audit(&db, "ada@solaris.test").await, vec![operator_row()]);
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
    assert!(audit(&db, "pending@solaris.test").await.is_empty());
    assert!(matches!(
        operator.grant_admin("not an email").await,
        Err(AppError::Validation(_))
    ));
}

/// Spec section 25: nobody makes a suspended user staff, the operator neither (a suspended
/// Admin would be refused everywhere, yet could not be suspended or demoted by the rules).
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_suspended_account_is_not_made_admin(db: PgPool) {
    let (svc, mailer) = test_service(db.clone());
    let ada = register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    testing::suspend(&db, ada).await;
    assert!(matches!(
        Operator::new(db.clone())
            .grant_admin("ada@solaris.test")
            .await,
        Err(AppError::Conflict(_))
    ));
    assert_eq!(role(&db, "ada@solaris.test").await, "user");
    assert!(audit(&db, "ada@solaris.test").await.is_empty());
}
