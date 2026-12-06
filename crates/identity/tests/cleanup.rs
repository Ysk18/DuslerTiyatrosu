//! The hourly clean-up (identity auth spec §5, §6; SEC-32).

mod common;

use std::sync::Arc;

use common::*;
use identity::{
    jobs,
    testing::{FixedClock, log_in_mobile, register_and_verify, test_service},
};
use sqlx::PgPool;

async fn backdate(db: &PgPool, email: &str, days: i64) {
    sqlx::query(
        "UPDATE identity.users SET created_at = now() - make_interval(days => $2) WHERE email = $1",
    )
    .bind(email)
    .bind(days as i32)
    .execute(db)
    .await
    .unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn cleanup_deletes_accounts_unverified_for_seven_days(db: PgPool) {
    let (svc, mailer) = test_service(db.clone());
    register(&svc, "six@solaris.test", "six_days").await;
    register(&svc, "eight@solaris.test", "eight_days").await;
    register_and_verify(&svc, &mailer, "verified@solaris.test", "verified", PASSWORD).await;
    backdate(&db, "six@solaris.test", 6).await;
    backdate(&db, "eight@solaris.test", 8).await;
    backdate(&db, "verified@solaris.test", 8).await;

    let report = jobs::cleanup(&svc).await.unwrap();

    assert_eq!(report.unverified_accounts, 1);
    let left: Vec<String> =
        sqlx::query_scalar("SELECT email::text FROM identity.users ORDER BY email")
            .fetch_all(&db)
            .await
            .unwrap();
    assert_eq!(left, ["six@solaris.test", "verified@solaris.test"]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn cleanup_deletes_expired_tokens_and_keeps_reuse_evidence(db: PgPool) {
    let (svc, mailer) = test_service(db.clone());
    let clock = FixedClock::default();
    let svc = svc.with_clock(Arc::new(clock.clone()));
    register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    let first = svc
        .login(login_input("ada@solaris.test", PASSWORD))
        .await
        .unwrap();
    let second = svc.refresh(&first.refresh_token, ip(1)).await.unwrap();

    // Used but unexpired: still needed to detect reuse. Presenting it again must still be seen
    // as reuse and end the session, so the live successor stops working too.
    jobs::cleanup(&svc).await.unwrap();
    assert!(matches!(
        svc.refresh(&first.refresh_token, ip(1)).await,
        Err(kernel::AppError::Unauthorized)
    ));
    assert!(
        svc.refresh(&second.refresh_token, ip(1)).await.is_err(),
        "the replayed token was recognised and revoked the session"
    );

    let email_tokens: i64 = sqlx::query_scalar("SELECT count(*) FROM identity.email_tokens")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(email_tokens, 0, "used verification links are gone");

    // After 91 days every token and the session have expired.
    clock.advance(91 * 24 * 60 * 60);
    let report = jobs::cleanup(&svc).await.unwrap();
    assert!(report.sessions >= 1, "{report:?}");
    let tokens: i64 = sqlx::query_scalar("SELECT count(*) FROM identity.refresh_tokens")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(tokens, 0);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn cleanup_sweeps_expired_tickets(db: PgPool) {
    let (svc, mailer) = test_service(db.clone());
    let clock = FixedClock::default();
    let svc = svc.with_clock(Arc::new(clock.clone()));
    register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    let actor = log_in_mobile(&svc, "ada@solaris.test", PASSWORD).await;
    svc.issue_ws_ticket(&actor).unwrap();
    svc.issue_web_handoff(&actor).await.unwrap();
    clock.advance(61);
    assert_eq!(jobs::cleanup(&svc).await.unwrap().codes, 2);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn cleanup_deletes_expired_passkey_challenges(db: PgPool) {
    // auth-passkey (spec §31): anonymous login starts write a row each; expired ones go.
    let (svc, _) = test_service(db.clone());
    for expires in [
        "now() - interval '1 second'",
        "now() + interval '5 minutes'",
    ] {
        let sql = format!(
            "INSERT INTO identity.webauthn_challenges (id, kind, state, expires_at)
             VALUES (gen_random_uuid(), 'login', '{{}}'::jsonb, {expires})"
        );
        // Only the two constant expressions above are formatted in.
        sqlx::query(sqlx::AssertSqlSafe(sql))
            .execute(&db)
            .await
            .unwrap();
    }

    assert_eq!(jobs::cleanup(&svc).await.unwrap().challenges, 1);
    let left: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM identity.webauthn_challenges WHERE expires_at > now()",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(left, 1);
}
