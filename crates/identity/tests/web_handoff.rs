//! Mobile → web hand-off code (identity auth spec §8.6, FR-01.20; SEC-ID-05). Only a session the
//! app made can issue a code (authz-hardening): a stolen web access token cannot become a new web
//! session.

mod common;

use std::sync::Arc;

use common::*;
use identity::{
    IdentityService, IssuedTokens, SessionClient,
    testing::{FixedClock, log_in, log_in_mobile, register_and_verify, subscribe, test_service},
};
use kernel::{Actor, ActorResolver, AppError, DomainEvent};
use sqlx::PgPool;

async fn ada(db: &PgPool) -> (IdentityService, Actor, FixedClock) {
    let (svc, mailer) = test_service(db.clone());
    let clock = FixedClock::default();
    let svc = svc.with_clock(Arc::new(clock.clone()));
    register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    let actor = log_in_mobile(&svc, "ada@solaris.test", PASSWORD).await;
    (svc, actor, clock)
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn code_redeems_once_into_a_new_session(db: PgPool) {
    let (svc, app_actor, _) = ada(&db).await;
    let code = svc.issue_web_handoff(&app_actor).await.unwrap();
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
    let code = svc.issue_web_handoff(&actor).await.unwrap();
    clock.advance(61);
    assert!(matches!(
        svc.redeem_web_handoff(&code.code, None, ip(1)).await,
        Err(AppError::Unauthorized)
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn code_of_a_revoked_session_is_unauthorized(db: PgPool) {
    let (svc, actor, _) = ada(&db).await;
    let code = svc.issue_web_handoff(&actor).await.unwrap();
    svc.logout_all(&actor).await.unwrap();
    assert!(matches!(
        svc.redeem_web_handoff(&code.code, None, ip(1)).await,
        Err(AppError::Unauthorized)
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn code_of_a_suspended_user_is_account_suspended(db: PgPool) {
    let (svc, actor, clock) = ada(&db).await;
    let code = svc.issue_web_handoff(&actor).await.unwrap();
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
        svc.issue_web_handoff(&actor).await.unwrap();
    }
    assert!(matches!(
        svc.issue_web_handoff(&actor).await,
        Err(AppError::RateLimited { .. })
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_web_session_cannot_issue_a_code(db: PgPool) {
    let (svc, app_actor, _) = ada(&db).await;
    let web = log_in(&svc, "ada@solaris.test", PASSWORD).await;
    // The same answer every time, never the limit: the route looks missing to a web session.
    for _ in 0..12 {
        assert!(matches!(
            svc.issue_web_handoff(&web).await,
            Err(AppError::NotFound)
        ));
    }
    // The refusals counted nothing: the app still has its whole budget.
    for _ in 0..10 {
        svc.issue_web_handoff(&app_actor).await.unwrap();
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_session_made_by_a_code_cannot_issue_another(db: PgPool) {
    let (svc, app_actor, _) = ada(&db).await;
    let code = svc.issue_web_handoff(&app_actor).await.unwrap();
    let web = svc
        .redeem_web_handoff(&code.code, None, ip(1))
        .await
        .unwrap();
    let web_actor = svc.resolve(&web.access_token).await.unwrap();
    assert!(matches!(
        svc.issue_web_handoff(&web_actor).await,
        Err(AppError::NotFound)
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_session_without_a_recorded_client_counts_as_web(db: PgPool) {
    // Sessions created before the column existed get its default: the web, which cannot issue.
    let (svc, app_actor, _) = ada(&db).await;
    sqlx::query("UPDATE identity.sessions SET client = DEFAULT WHERE id = $1")
        .bind(app_actor.session.0)
        .execute(&db)
        .await
        .unwrap();
    assert!(matches!(
        svc.issue_web_handoff(&app_actor).await,
        Err(AppError::NotFound)
    ));
    let other = sqlx::query("UPDATE identity.sessions SET client = 'desktop' WHERE id = $1")
        .bind(app_actor.session.0)
        .execute(&db)
        .await;
    assert!(other.is_err(), "only 'web' and 'mobile' are stored");
}

// SR-27 (#280, ADR 0036): the web session a code makes lives only as long as the app session
// that issued it.

/// Ada's app session (its tokens, to log out or refresh with) and the web session a code from it
/// made.
async fn app_and_handoff_web(
    db: &PgPool,
) -> (IdentityService, IssuedTokens, IssuedTokens, FixedClock) {
    let (svc, mailer) = test_service(db.clone());
    let clock = FixedClock::default();
    let svc = svc.with_clock(Arc::new(clock.clone()));
    register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    let app = svc
        .login_from(
            SessionClient::Mobile,
            login_input("ada@solaris.test", PASSWORD),
        )
        .await
        .unwrap();
    let app_actor = svc.resolve(&app.access_token).await.unwrap();
    let code = svc.issue_web_handoff(&app_actor).await.unwrap();
    let web = svc
        .redeem_web_handoff(&code.code, Some("browser"), ip(1))
        .await
        .unwrap();
    (svc, app, web, clock)
}

async fn assert_ended(svc: &IdentityService, web: &IssuedTokens) {
    assert!(
        matches!(
            svc.resolve(&web.access_token).await,
            Err(AppError::Unauthorized)
        ),
        "the web access token no longer resolves"
    );
    assert!(
        matches!(
            svc.refresh(&web.refresh_token, ip(1)).await,
            Err(AppError::Unauthorized)
        ),
        "the web refresh token no longer works"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn logging_out_in_the_app_ends_the_web_session_its_code_made(db: PgPool) {
    let (svc, app, web, _) = app_and_handoff_web(&db).await;
    let mut events = subscribe(&svc);

    svc.logout(Some(&app.refresh_token)).await.unwrap();

    assert_ended(&svc, &web).await;
    // One event for both, so the browser's sockets close too.
    match events.try_recv().unwrap() {
        DomainEvent::SessionsRevoked { sessions, .. } => {
            let mut sessions = sessions;
            sessions.sort_by_key(|session| session.0);
            let mut expected = vec![app.session, web.session];
            expected.sort_by_key(|session| session.0);
            assert_eq!(sessions, expected);
        }
        other => panic!("unexpected event {other:?}"),
    }
    let reason: Option<String> =
        sqlx::query_scalar("SELECT revoked_reason FROM identity.sessions WHERE id = $1")
            .bind(web.session.0)
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(reason.as_deref(), Some("logout"));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn reuse_of_the_apps_refresh_token_ends_the_web_session(db: PgPool) {
    let (svc, app, web, _) = app_and_handoff_web(&db).await;
    svc.refresh(&app.refresh_token, ip(1)).await.unwrap();

    // The old app token again: reuse revokes the app session, and with it the browser's.
    assert!(matches!(
        svc.refresh(&app.refresh_token, ip(1)).await,
        Err(AppError::Unauthorized)
    ));

    assert_ended(&svc, &web).await;
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_expired_app_session_ends_the_web_sessions_refresh(db: PgPool) {
    let (svc, app, web, _) = app_and_handoff_web(&db).await;
    // The app session reached its absolute end (nothing revoked it).
    sqlx::query("UPDATE identity.sessions SET expires_at = created_at WHERE id = $1")
        .bind(app.session.0)
        .execute(&db)
        .await
        .unwrap();

    assert_ended(&svc, &web).await;
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_web_session_the_clean_up_left_without_its_app_session_is_ended(db: PgPool) {
    let (svc, app, web, _) = app_and_handoff_web(&db).await;
    sqlx::query("DELETE FROM identity.sessions WHERE id = $1")
        .bind(app.session.0)
        .execute(&db)
        .await
        .unwrap();

    assert!(matches!(
        svc.refresh(&web.refresh_token, ip(1)).await,
        Err(AppError::Unauthorized)
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_web_login_is_not_tied_to_the_app(db: PgPool) {
    let (svc, app, _, _) = app_and_handoff_web(&db).await;
    let login = svc
        .login(login_input("ada@solaris.test", PASSWORD))
        .await
        .unwrap();

    svc.logout(Some(&app.refresh_token)).await.unwrap();

    svc.resolve(&login.access_token).await.unwrap();
    svc.refresh(&login.refresh_token, ip(1)).await.unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn logging_out_in_the_browser_leaves_the_app_logged_in(db: PgPool) {
    let (svc, app, web, _) = app_and_handoff_web(&db).await;

    svc.logout(Some(&web.refresh_token)).await.unwrap();

    svc.resolve(&app.access_token).await.unwrap();
    svc.refresh(&app.refresh_token, ip(1)).await.unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_password_change_in_the_browser_keeps_the_browser_logged_in(db: PgPool) {
    // The change ends every other session, the app's too; the browser proved the password, so
    // it stays logged in on its own.
    let (svc, app, web, clock) = app_and_handoff_web(&db).await;
    let web_actor = svc.resolve(&web.access_token).await.unwrap();

    svc.change_password(
        &web_actor,
        PASSWORD.to_owned(),
        "another long passphrase entirely".to_owned(),
    )
    .await
    .unwrap();
    clock.advance(1);

    assert!(matches!(
        svc.refresh(&app.refresh_token, ip(1)).await,
        Err(AppError::Unauthorized)
    ));
    svc.resolve(&web.access_token).await.unwrap();
    svc.refresh(&web.refresh_token, ip(1)).await.unwrap();
}
