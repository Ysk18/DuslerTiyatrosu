//! WebSocket tickets and the session re-check after `Hub::connect` (identity auth spec §8.4,
//! §11.3; SEC-05, SEC-102, SEC-103).

mod common;

use std::sync::Arc;

use common::*;
use identity::{
    IdentityService,
    testing::{FixedClock, log_in, register_and_verify, test_service},
};
use kernel::{Actor, AppError, Role};
use sqlx::PgPool;

async fn ada(db: &PgPool) -> (IdentityService, Actor, FixedClock) {
    let (svc, mailer) = test_service(db.clone());
    let clock = FixedClock::default();
    let svc = svc.with_clock(Arc::new(clock.clone()));
    register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    let actor = log_in(&svc, "ada@solaris.test", PASSWORD).await;
    (svc, actor, clock)
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn ticket_redeems_once(db: PgPool) {
    let (svc, actor, _) = ada(&db).await;
    let ticket = svc.issue_ws_ticket(&actor).unwrap();
    assert_eq!(ticket.expires_in, 30);
    assert_eq!(ticket.ticket.len(), 43);
    assert_eq!(svc.redeem_ws_ticket(&ticket.ticket).await.unwrap(), actor);
    assert!(matches!(
        svc.redeem_ws_ticket(&ticket.ticket).await,
        Err(AppError::Unauthorized)
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn ticket_expires_after_30_seconds(db: PgPool) {
    let (svc, actor, clock) = ada(&db).await;
    let fresh = svc.issue_ws_ticket(&actor).unwrap();
    let stale = svc.issue_ws_ticket(&actor).unwrap();
    clock.advance(29);
    svc.redeem_ws_ticket(&fresh.ticket).await.unwrap();
    clock.advance(2);
    assert!(matches!(
        svc.redeem_ws_ticket(&stale.ticket).await,
        Err(AppError::Unauthorized)
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn unknown_ticket_is_unauthorized(db: PgPool) {
    let (svc, _, _) = ada(&db).await;
    assert!(matches!(
        svc.redeem_ws_ticket("nope").await,
        Err(AppError::Unauthorized)
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn ticket_for_a_revoked_session_is_unauthorized(db: PgPool) {
    let (svc, actor, _) = ada(&db).await;
    let ticket = svc.issue_ws_ticket(&actor).unwrap();
    svc.logout_all(&actor).await.unwrap();
    assert!(matches!(
        svc.redeem_ws_ticket(&ticket.ticket).await,
        Err(AppError::Unauthorized)
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn ticket_for_a_suspended_user_is_account_suspended(db: PgPool) {
    let (svc, actor, clock) = ada(&db).await;
    let ticket = svc.issue_ws_ticket(&actor).unwrap();
    suspend(&db, actor.id.0).await;
    clock.advance(5);
    assert!(matches!(
        svc.redeem_ws_ticket(&ticket.ticket).await,
        Err(AppError::AccountSuspended)
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn ticket_carries_the_current_role(db: PgPool) {
    let (svc, actor, _) = ada(&db).await;
    let ticket = svc.issue_ws_ticket(&actor).unwrap();
    sqlx::query("UPDATE identity.users SET role = 'moderator'")
        .execute(&db)
        .await
        .unwrap();
    assert_eq!(
        svc.redeem_ws_ticket(&ticket.ticket).await.unwrap().role,
        Role::Moderator
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn sweep_removes_expired_tickets(db: PgPool) {
    let (svc, actor, clock) = ada(&db).await;
    svc.issue_ws_ticket(&actor).unwrap();
    svc.issue_ws_ticket(&actor).unwrap();
    clock.advance(31);
    let live = svc.issue_ws_ticket(&actor).unwrap();
    assert_eq!(svc.sweep_ws_tickets(), 2);
    svc.redeem_ws_ticket(&live.ticket).await.unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn active_session_passes_the_recheck(db: PgPool) {
    let (svc, actor, _) = ada(&db).await;
    svc.ensure_session_active(&actor).await.unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn revoked_session_fails_the_recheck(db: PgPool) {
    let (svc, actor, _) = ada(&db).await;
    svc.logout_all(&actor).await.unwrap();
    assert!(matches!(
        svc.ensure_session_active(&actor).await,
        Err(AppError::Unauthorized)
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn suspended_user_fails_the_recheck(db: PgPool) {
    let (svc, actor, clock) = ada(&db).await;
    suspend(&db, actor.id.0).await;
    clock.advance(5);
    assert!(matches!(
        svc.ensure_session_active(&actor).await,
        Err(AppError::AccountSuspended)
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn deleted_user_fails_the_recheck(db: PgPool) {
    let (svc, actor, _) = ada(&db).await;
    sqlx::query("DELETE FROM identity.users")
        .execute(&db)
        .await
        .unwrap();
    assert!(matches!(
        svc.ensure_session_active(&actor).await,
        Err(AppError::Unauthorized)
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn thirty_first_ticket_in_a_minute_is_rate_limited(db: PgPool) {
    let (svc, actor, _) = ada(&db).await;
    for _ in 0..30 {
        svc.issue_ws_ticket(&actor).unwrap();
    }
    assert!(matches!(
        svc.issue_ws_ticket(&actor),
        Err(AppError::RateLimited { .. })
    ));
}
