//! Mobile → web hand-off code (identity auth spec §8.6, FR-01.20; SEC-ID-05).

mod common;

use std::sync::Arc;

use common::*;
use identity::{
    IdentityService,
    testing::{FixedClock, log_in, register_and_verify, test_service},
};
use kernel::{Actor, ActorResolver, AppError};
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
async fn code_redeems_once_into_a_new_session(db: PgPool) {
    let (svc, app_actor, _) = ada(&db).await;
    let code = svc.issue_web_handoff(&app_actor).unwrap();
    assert_eq!(code.expires_in, 60);

    let web = svc
        .redeem_web_handoff(&code.code, Some("browser"), ip(1))
        .await
        .unwrap();
    assert_eq!(web.user.id, app_actor.id.0);
    assert_ne!(
        web.session, app_actor.session,
        "the browser gets its own session"
    );
    let web_actor = svc.resolve(&web.access_token).await.unwrap();
    assert_eq!(web_actor.id, app_actor.id);

    let again = svc.redeem_web_handoff(&code.code, None, ip(1)).await;
    assert!(matches!(again, Err(AppError::Unauthorized)));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn code_expires_after_60_seconds(db: PgPool) {
    let (svc, actor, clock) = ada(&db).await;
    let code = svc.issue_web_handoff(&actor).unwrap();
    clock.advance(61);
    assert!(matches!(
        svc.redeem_web_handoff(&code.code, None, ip(1)).await,
        Err(AppError::Unauthorized)
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn code_of_a_revoked_session_is_unauthorized(db: PgPool) {
    let (svc, actor, _) = ada(&db).await;
    let code = svc.issue_web_handoff(&actor).unwrap();
    svc.logout_all(&actor).await.unwrap();
    assert!(matches!(
        svc.redeem_web_handoff(&code.code, None, ip(1)).await,
        Err(AppError::Unauthorized)
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn code_of_a_suspended_user_is_account_suspended(db: PgPool) {
    let (svc, actor, clock) = ada(&db).await;
    let code = svc.issue_web_handoff(&actor).unwrap();
    suspend(&db, actor.id.0).await;
    clock.advance(5);
    assert!(matches!(
        svc.redeem_web_handoff(&code.code, None, ip(1)).await,
        Err(AppError::AccountSuspended)
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_ws_ticket_is_not_a_handoff_code(db: PgPool) {
    let (svc, actor, _) = ada(&db).await;
    let ticket = svc.issue_ws_ticket(&actor).unwrap();
    assert!(matches!(
        svc.redeem_web_handoff(&ticket.ticket, None, ip(1)).await,
        Err(AppError::Unauthorized)
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn eleventh_code_in_a_minute_is_rate_limited(db: PgPool) {
    let (svc, actor, _) = ada(&db).await;
    for _ in 0..10 {
        svc.issue_web_handoff(&actor).unwrap();
    }
    assert!(matches!(
        svc.issue_web_handoff(&actor),
        Err(AppError::RateLimited { .. })
    ));
}
