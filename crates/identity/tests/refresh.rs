//! Refresh-token rotation with strict reuse detection (identity auth spec §7.2; SEC-11, SEC-62,
//! SEC-63, SEC-81).

mod common;

use std::sync::Arc;

use common::*;
use identity::{
    IdentityService, IssuedTokens,
    testing::{FixedClock, register_and_verify, subscribe, test_service},
};
use kernel::{AppError, DomainEvent};
use sqlx::PgPool;

async fn logged_in(db: &PgPool) -> (IdentityService, IssuedTokens, FixedClock) {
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
async fn refresh_rotates_the_token(db: PgPool) {
    let (svc, first, _) = logged_in(&db).await;
    let second = svc.refresh(&first.refresh_token, ip(1)).await.unwrap();
    assert_ne!(second.refresh_token, first.refresh_token);
    assert_eq!(second.session, first.session);
    assert_eq!(second.user.id, first.user.id);
    let third = svc.refresh(&second.refresh_token, ip(1)).await.unwrap();
    assert_eq!(third.session, first.session);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn unknown_refresh_token_is_unauthorized(db: PgPool) {
    let (svc, _, _) = logged_in(&db).await;
    assert!(matches!(
        svc.refresh("nope", ip(1)).await,
        Err(AppError::Unauthorized)
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
#[tracing_test::traced_test]
async fn reuse_revokes_session(db: PgPool) {
    let (svc, first, _) = logged_in(&db).await;
    let mut events = subscribe(&svc);
    let second = svc.refresh(&first.refresh_token, ip(1)).await.unwrap();

    assert!(matches!(
        svc.refresh(&first.refresh_token, ip(1)).await,
        Err(AppError::Unauthorized)
    ));
    assert!(matches!(
        svc.refresh(&second.refresh_token, ip(1)).await,
        Err(AppError::Unauthorized)
    ));
    assert_eq!(
        events.try_recv().unwrap(),
        DomainEvent::SessionsRevoked {
            user: kernel::UserId(first.user.id),
            sessions: vec![first.session],
        }
    );
    assert!(logs_contain("refresh token reuse"));
    assert!(!logs_contain(&first.refresh_token));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn concurrent_refresh_with_same_token_revokes_session(db: PgPool) {
    let (svc, first, _) = logged_in(&db).await;
    let (a, b) = tokio::join!(
        svc.refresh(&first.refresh_token, ip(1)),
        svc.refresh(&first.refresh_token, ip(2))
    );
    let winners: Vec<_> = [a, b].into_iter().filter_map(Result::ok).collect();
    assert_eq!(winners.len(), 1, "exactly one refresh succeeds");
    // The loser was treated as reuse: the session is gone for both.
    assert!(svc.refresh(&winners[0].refresh_token, ip(1)).await.is_err());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn expired_refresh_token_is_unauthorized(db: PgPool) {
    let (svc, first, clock) = logged_in(&db).await;
    clock.advance(30 * 24 * 60 * 60 + 1);
    assert!(matches!(
        svc.refresh(&first.refresh_token, ip(1)).await,
        Err(AppError::Unauthorized)
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn refresh_after_absolute_expiry_is_unauthorized(db: PgPool) {
    let (svc, mut tokens, clock) = logged_in(&db).await;
    // Refresh every 20 days: each token is young, but the session ends after 90 days.
    for _ in 0..4 {
        clock.advance(20 * 24 * 60 * 60);
        tokens = svc.refresh(&tokens.refresh_token, ip(1)).await.unwrap();
    }
    clock.advance(11 * 24 * 60 * 60);
    assert!(matches!(
        svc.refresh(&tokens.refresh_token, ip(1)).await,
        Err(AppError::Unauthorized)
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn refresh_token_never_outlives_the_session(db: PgPool) {
    let (svc, mut tokens, clock) = logged_in(&db).await;
    // At day 75 a new token would live until day 105; the session ends at day 90.
    for _ in 0..3 {
        clock.advance(25 * 24 * 60 * 60);
        tokens = svc.refresh(&tokens.refresh_token, ip(1)).await.unwrap();
    }
    let (token_end, session_end): (time::OffsetDateTime, time::OffsetDateTime) = sqlx::query_as(
        "SELECT r.expires_at, s.expires_at FROM identity.refresh_tokens r
           JOIN identity.sessions s ON s.id = r.session_id WHERE r.used_at IS NULL",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(token_end, session_end);
    let _ = tokens;
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn refresh_for_suspended_user_is_forbidden(db: PgPool) {
    let (svc, first, clock) = logged_in(&db).await;
    suspend(&db, first.user.id).await;
    clock.advance(5);
    assert!(matches!(
        svc.refresh(&first.refresh_token, ip(1)).await,
        Err(AppError::AccountSuspended)
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn successful_refreshes_from_one_address_are_not_limited(db: PgPool) {
    // SR-07 (#260): every client behind one address refreshes every 15 minutes; only failed
    // refreshes count per IP.
    let (svc, mut tokens, _) = logged_in(&db).await;
    for _ in 0..31 {
        tokens = svc.refresh(&tokens.refresh_token, ip(9)).await.unwrap();
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn thirty_failed_refreshes_in_a_minute_limit_only_failures_of_the_address(db: PgPool) {
    // SR-07: junk from one address uses up its budget, but a valid token behind the same address
    // still rotates; only the next failure is refused.
    let (svc, tokens, _) = logged_in(&db).await;
    for _ in 0..30 {
        let result = svc.refresh("not-a-token", ip(9)).await.map(|_| ());
        assert!(matches!(result, Err(AppError::Unauthorized)), "{result:?}");
    }
    svc.refresh(&tokens.refresh_token, ip(9)).await.unwrap();
    let result = svc.refresh("not-a-token", ip(9)).await.map(|_| ());
    assert!(
        matches!(result, Err(AppError::RateLimited { .. })),
        "{result:?}"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn refresh_for_an_unverified_user_is_unauthorized(db: PgPool) {
    // The same checks as the access-token resolver (spec §7.2: "still verified").
    let (svc, first, _) = logged_in(&db).await;
    sqlx::query("UPDATE identity.users SET email_verified_at = NULL")
        .execute(&db)
        .await
        .unwrap();
    assert!(matches!(
        svc.refresh(&first.refresh_token, ip(1)).await,
        Err(AppError::Unauthorized)
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn refresh_racing_the_cleanup_never_fails_internally(db: PgPool) {
    // Refresh locked the token, then the session; the clean-up deletes the session, then
    // cascades to its tokens. Racing, they deadlocked.
    let (svc, first, clock) = logged_in(&db).await;
    clock.advance(91 * 24 * 60 * 60); // the session has ended: the clean-up deletes it
    let mut holder = db.begin().await.unwrap();
    sqlx::query("SELECT 1 FROM identity.sessions FOR UPDATE")
        .execute(&mut *holder)
        .await
        .unwrap();
    let cleanup = tokio::spawn({
        let svc = svc.clone();
        async move { identity::jobs::cleanup(&svc).await }
    });
    wait_for_lock_waiters(&db, 1).await;
    let refresh = tokio::spawn({
        let svc = svc.clone();
        async move { svc.refresh(&first.refresh_token, ip(1)).await }
    });
    wait_for_lock_waiters(&db, 2).await;
    holder.commit().await.unwrap();

    let cleaned = cleanup.await.unwrap();
    assert!(cleaned.is_ok(), "{cleaned:?}");
    let refreshed = refresh.await.unwrap();
    assert!(
        matches!(refreshed, Err(AppError::Unauthorized)),
        "{:?}",
        refreshed.map(|tokens| tokens.session)
    );
}
