//! Access-token resolution: one query checks session, suspension and role (identity auth spec
//! §7.1; SEC-02, SEC-12).

mod common;

use std::sync::Arc;

use common::*;
use identity::testing::{FixedClock, register_and_verify, test_service};
use kernel::{ActorResolver, AppError, Role};
use sqlx::PgPool;

async fn logged_in(
    db: &PgPool,
) -> (
    identity::IdentityService,
    identity::IssuedTokens,
    FixedClock,
) {
    let (svc, mailer) = test_service(db.clone());
    let clock = FixedClock::default();
    let svc = svc.with_clock(Arc::new(clock.clone()));
    register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    let tokens = svc
        .login(login_input("ada@solaris.test", PASSWORD))
        .await
        .unwrap();
    (svc, tokens, clock)
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn valid_token_resolves_to_actor_with_session(db: PgPool) {
    let (svc, tokens, _) = logged_in(&db).await;
    let actor = svc.resolve(&tokens.access_token).await.unwrap();
    assert_eq!(actor.id.0, tokens.user.id);
    assert_eq!(actor.role, Role::User);
    assert_eq!(actor.session, tokens.session);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn expired_access_token_is_unauthorized(db: PgPool) {
    let (svc, tokens, clock) = logged_in(&db).await;
    clock.advance(900 + 31);
    assert!(matches!(
        svc.resolve(&tokens.access_token).await,
        Err(AppError::Unauthorized)
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn revoked_session_is_unauthorized(db: PgPool) {
    let (svc, tokens, _) = logged_in(&db).await;
    sqlx::query("UPDATE identity.sessions SET revoked_at = now(), revoked_reason = 'logout'")
        .execute(&db)
        .await
        .unwrap();
    assert!(matches!(
        svc.resolve(&tokens.access_token).await,
        Err(AppError::Unauthorized)
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn expired_session_is_unauthorized(db: PgPool) {
    let (svc, tokens, clock) = logged_in(&db).await;
    sqlx::query("UPDATE identity.sessions SET expires_at = now() - interval '1 second'")
        .execute(&db)
        .await
        .unwrap();
    // The fixture uses the database clock; move the service clock past it.
    clock.advance(5);
    assert!(matches!(
        svc.resolve(&tokens.access_token).await,
        Err(AppError::Unauthorized)
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn deleted_user_is_unauthorized(db: PgPool) {
    let (svc, tokens, _) = logged_in(&db).await;
    sqlx::query("DELETE FROM identity.users")
        .execute(&db)
        .await
        .unwrap();
    assert!(matches!(
        svc.resolve(&tokens.access_token).await,
        Err(AppError::Unauthorized)
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn suspended_user_is_account_suspended(db: PgPool) {
    let (svc, tokens, clock) = logged_in(&db).await;
    suspend(&db, tokens.user.id).await;
    clock.advance(5);
    assert!(matches!(
        svc.resolve(&tokens.access_token).await,
        Err(AppError::AccountSuspended)
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn lifted_or_ended_suspension_no_longer_blocks(db: PgPool) {
    let (svc, tokens, clock) = logged_in(&db).await;
    suspend(&db, tokens.user.id).await;
    // The fixture uses the database clock; move the service clock past it, so the suspension is
    // really active before it is lifted.
    clock.advance(5);
    assert!(matches!(
        svc.resolve(&tokens.access_token).await,
        Err(AppError::AccountSuspended)
    ));
    sqlx::query("UPDATE identity.suspensions SET lifted_at = now()")
        .execute(&db)
        .await
        .unwrap();
    svc.resolve(&tokens.access_token).await.unwrap();

    sqlx::query(
        "INSERT INTO identity.suspensions (id, user_id, reason, starts_at, ends_at)
         VALUES (gen_random_uuid(), $1, 'past', now() - interval '2 days', now() - interval '1 day')",
    )
    .bind(tokens.user.id)
    .execute(&db)
    .await
    .unwrap();
    svc.resolve(&tokens.access_token).await.unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn role_change_takes_effect_on_the_next_request(db: PgPool) {
    let (svc, tokens, _) = logged_in(&db).await;
    sqlx::query("UPDATE identity.users SET role = 'admin'")
        .execute(&db)
        .await
        .unwrap();
    assert_eq!(
        svc.resolve(&tokens.access_token).await.unwrap().role,
        Role::Admin
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn garbage_token_is_unauthorized_without_a_query(db: PgPool) {
    let (svc, _, _) = logged_in(&db).await;
    // With the pool closed, any query would fail as an internal error instead.
    db.close().await;
    assert!(matches!(
        svc.resolve("garbage").await,
        Err(AppError::Unauthorized)
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn unverified_user_is_unauthorized(db: PgPool) {
    let (svc, tokens, _) = logged_in(&db).await;
    sqlx::query("UPDATE identity.users SET email_verified_at = NULL")
        .execute(&db)
        .await
        .unwrap();
    assert!(matches!(
        svc.resolve(&tokens.access_token).await,
        Err(AppError::Unauthorized)
    ));
}
