//! The helpers other crates' tests use (identity auth spec §11.6).

mod common;

use common::*;
use identity::testing::{log_in, register_and_verify, set_role, suspend, test_service, user};
use kernel::{ActorResolver, AppError, Role};
use sqlx::PgPool;

#[sqlx::test(migrations = "../../db/migrations")]
async fn suspend_and_set_role_take_effect_on_the_next_request(db: PgPool) {
    let (svc, mailer) = test_service(db.clone());
    let id = register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    let tokens = svc
        .login(login_input("ada@solaris.test", PASSWORD))
        .await
        .unwrap();

    set_role(&db, id, Role::Moderator).await;
    assert_eq!(
        svc.resolve(&tokens.access_token).await.unwrap().role,
        Role::Moderator
    );
    assert_eq!(
        log_in(&svc, "ada@solaris.test", PASSWORD).await.role,
        Role::Moderator
    );

    suspend(&db, id).await;
    assert!(matches!(
        svc.resolve(&tokens.access_token).await,
        Err(AppError::AccountSuspended)
    ));
    assert!(svc.policy().is_suspended(id).await.unwrap());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn user_inserts_a_verified_account_without_a_password(db: PgPool) {
    let first = user(&db).await;
    let second = user(&db).await;
    assert_ne!(first, second);

    for id in [first, second] {
        let (verified, password): (bool, bool) = sqlx::query_as(
            "SELECT email_verified_at IS NOT NULL, password_hash IS NOT NULL
             FROM identity.users WHERE id = $1",
        )
        .bind(id.0)
        .fetch_one(&db)
        .await
        .expect("the user row exists");
        assert!(
            verified,
            "verified, so rules that need a verified user see one"
        );
        assert!(!password, "no password: nobody can log in as a test row");
    }
}
