//! The suspension notice for a suspended user (BG-ID-04, FR-02.10, W-AUTH-09, M-AUTH-08, UI-014;
//! SEC-ID-29): a proof without a session, no tokens, login's, refresh's and Google's limits.

mod common;

use std::sync::Arc;

use common::*;
use identity::{
    IdentityService, LoginInput, SuspensionNotice, SuspensionProof,
    config::Clock,
    mail::MemoryMailer,
    testing::{
        FixedClock, google_sign_in, google_test_service, google_token, register_and_verify,
        test_service,
    },
};
use kernel::{AppError, UserId};
use sqlx::PgPool;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

/// A service on a fixed clock with a verified `ada`.
async fn ada(db: &PgPool) -> (IdentityService, Arc<MemoryMailer>, FixedClock, UserId) {
    let (svc, mailer) = test_service(db.clone());
    let clock = FixedClock::default();
    let svc = svc.with_clock(Arc::new(clock.clone()));
    let id = register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    (svc, mailer, clock, id)
}

async fn login(svc: &IdentityService) -> identity::IssuedTokens {
    svc.login(LoginInput {
        email: "ada@solaris.test".to_owned(),
        password: PASSWORD.to_owned(),
        user_agent: None,
        ip: ip(1),
    })
    .await
    .unwrap()
}

/// Records a suspension of `user`; returns its id.
async fn suspension(
    db: &PgPool,
    user: UserId,
    reason: &str,
    starts_at: OffsetDateTime,
    ends_at: Option<OffsetDateTime>,
) -> Uuid {
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO identity.suspensions (id, user_id, reason, starts_at, ends_at)
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(id)
    .bind(user.0)
    .bind(reason)
    .bind(starts_at)
    .bind(ends_at)
    .execute(db)
    .await
    .unwrap();
    id
}

async fn lift(db: &PgPool, suspension: Uuid, at: OffsetDateTime) {
    sqlx::query("UPDATE identity.suspensions SET lifted_at = $2 WHERE id = $1")
        .bind(suspension)
        .bind(at)
        .execute(db)
        .await
        .unwrap();
}

/// `now` as the database keeps it (microseconds).
fn stored(now: OffsetDateTime) -> OffsetDateTime {
    now.replace_nanosecond(now.nanosecond() / 1000 * 1000)
        .unwrap()
}

fn password(pw: &str) -> SuspensionProof {
    SuspensionProof::Password {
        email: "ada@solaris.test".to_owned(),
        password: pw.to_owned(),
    }
}

/// Sessions and refresh tokens of every user, for "nothing was written".
async fn session_state(db: &PgPool) -> (i64, i64, i64) {
    sqlx::query_as(
        "SELECT (SELECT count(*) FROM identity.sessions),
                (SELECT count(*) FROM identity.sessions WHERE revoked_at IS NOT NULL),
                (SELECT count(*) FROM identity.refresh_tokens WHERE used_at IS NOT NULL)",
    )
    .fetch_one(db)
    .await
    .unwrap()
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn refresh_token_proof_returns_reason_and_end(db: PgPool) {
    let (svc, _, clock, ada) = ada(&db).await;
    let tokens = login(&svc).await;
    let starts = clock.now() - Duration::minutes(1);
    let ends = clock.now() + Duration::days(7);
    suspension(&db, ada, "Spam in reviews.", starts, Some(ends)).await;

    let notice = svc
        .suspension_notice(SuspensionProof::RefreshToken(tokens.refresh_token), ip(1))
        .await
        .unwrap();

    assert_eq!(
        notice,
        SuspensionNotice {
            reason: "Spam in reviews.".to_owned(),
            starts_at: stored(starts),
            ends_at: Some(stored(ends)),
        }
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn refresh_token_proof_issues_and_rotates_nothing(db: PgPool) {
    let (svc, _, clock, ada) = ada(&db).await;
    let tokens = login(&svc).await;
    let id = suspension(&db, ada, "Spam.", clock.now() - Duration::minutes(1), None).await;
    let before = session_state(&db).await;

    for _ in 0..2 {
        svc.suspension_notice(
            SuspensionProof::RefreshToken(tokens.refresh_token.clone()),
            ip(1),
        )
        .await
        .unwrap();
    }
    assert_eq!(session_state(&db).await, before);

    // Lifted: the same token still refreshes once.
    lift(&db, id, clock.now()).await;
    clock.advance(1);
    svc.refresh(&tokens.refresh_token, ip(1)).await.unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn old_rotated_refresh_token_is_401_and_revokes_nothing(db: PgPool) {
    let (svc, _, clock, ada) = ada(&db).await;
    let old = login(&svc).await.refresh_token;
    let new = svc.refresh(&old, ip(1)).await.unwrap().refresh_token;
    suspension(&db, ada, "Spam.", clock.now() - Duration::minutes(1), None).await;
    let before = session_state(&db).await;

    let result = svc
        .suspension_notice(SuspensionProof::RefreshToken(old), ip(1))
        .await;
    assert!(matches!(result, Err(AppError::Unauthorized)), "{result:?}");
    assert_eq!(session_state(&db).await, before, "no reuse revocation");
    svc.suspension_notice(SuspensionProof::RefreshToken(new), ip(1))
        .await
        .unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn expired_or_unknown_refresh_token_is_401(db: PgPool) {
    let (svc, _, clock, ada) = ada(&db).await;
    let tokens = login(&svc).await;
    suspension(&db, ada, "Spam.", clock.now() - Duration::minutes(1), None).await;

    let unknown = svc
        .suspension_notice(SuspensionProof::RefreshToken("nope".to_owned()), ip(1))
        .await;
    assert!(
        matches!(unknown, Err(AppError::Unauthorized)),
        "{unknown:?}"
    );

    clock.advance(31 * 24 * 3600);
    let expired = svc
        .suspension_notice(SuspensionProof::RefreshToken(tokens.refresh_token), ip(1))
        .await;
    assert!(
        matches!(expired, Err(AppError::Unauthorized)),
        "{expired:?}"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn password_proof_returns_notice(db: PgPool) {
    let (svc, _, clock, ada) = ada(&db).await;
    suspension(
        &db,
        ada,
        "Harassment.",
        clock.now() - Duration::minutes(1),
        None,
    )
    .await;
    let before = session_state(&db).await;

    let notice = svc
        .suspension_notice(password(PASSWORD), ip(1))
        .await
        .unwrap();

    assert_eq!(notice.reason, "Harassment.");
    assert_eq!(notice.ends_at, None);
    assert_eq!(session_state(&db).await, before, "no session started");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn wrong_password_is_401_and_counts_as_a_login_failure(db: PgPool) {
    let (svc, _, clock, ada) = ada(&db).await;
    suspension(&db, ada, "Spam.", clock.now() - Duration::minutes(1), None).await;

    for _ in 0..5 {
        let result = svc
            .suspension_notice(password("not the password at all"), ip(1))
            .await;
        assert!(matches!(result, Err(AppError::Unauthorized)), "{result:?}");
    }
    // Five failures for this e-mail from this address: login's own budget there is spent too
    // (failures count per e-mail and address, ADR 0035).
    let login = |last| {
        svc.login(LoginInput {
            email: "ada@solaris.test".to_owned(),
            password: PASSWORD.to_owned(),
            user_agent: None,
            ip: ip(last),
        })
    };
    let result = login(1).await.map(|_| ());
    assert!(
        matches!(result, Err(AppError::RateLimited { .. })),
        "{result:?}"
    );
    // From another address the right password is refused only for the suspension.
    let result = login(2).await.map(|_| ());
    assert!(
        matches!(result, Err(AppError::AccountSuspended)),
        "{result:?}"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn unknown_email_is_401(db: PgPool) {
    let (svc, _) = test_service(db);
    let result = svc
        .suspension_notice(
            SuspensionProof::Password {
                email: "nobody@solaris.test".to_owned(),
                password: PASSWORD.to_owned(),
            },
            ip(1),
        )
        .await;
    assert!(matches!(result, Err(AppError::Unauthorized)), "{result:?}");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn password_proofs_share_logins_per_ip_failure_limit(db: PgPool) {
    // Login's limits (ADR 0035): correct proofs never count per IP (SR-07), failed ones do.
    let (svc, _, clock, ada) = ada(&db).await;
    suspension(&db, ada, "Spam.", clock.now() - Duration::minutes(1), None).await;
    for _ in 0..31 {
        svc.suspension_notice(password(PASSWORD), ip(3))
            .await
            .unwrap();
    }
    for n in 0..30 {
        let unknown = SuspensionProof::Password {
            email: format!("nobody{n}@solaris.test"),
            password: PASSWORD.to_owned(),
        };
        let result = svc.suspension_notice(unknown, ip(3)).await.map(|_| ());
        assert!(matches!(result, Err(AppError::Unauthorized)), "{result:?}");
    }
    let result = svc.suspension_notice(password(PASSWORD), ip(3)).await;
    assert!(
        matches!(result, Err(AppError::RateLimited { .. })),
        "{result:?}"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn google_proof_returns_notice(db: PgPool) {
    let (svc, _, keys) = google_test_service(db.clone());
    let ece = google_sign_in(&svc, &keys, "sub-ece", "ece@gmail.com")
        .await
        .unwrap()
        .tokens
        .user
        .id;
    suspension(
        &db,
        UserId(ece),
        "Spoilers.",
        OffsetDateTime::now_utc() - Duration::minutes(1),
        None,
    )
    .await;

    let notice = svc
        .suspension_notice(
            SuspensionProof::Google(google_token(&keys, "sub-ece", "ece@gmail.test")),
            ip(1),
        )
        .await
        .unwrap();
    assert_eq!(notice.reason, "Spoilers.");

    // A Google account linked to nobody proves nothing.
    let result = svc
        .suspension_notice(
            SuspensionProof::Google(google_token(&keys, "sub-other", "other@gmail.test")),
            ip(1),
        )
        .await;
    assert!(matches!(result, Err(AppError::Unauthorized)), "{result:?}");
    let result = svc
        .suspension_notice(SuspensionProof::Google("not-a-token".to_owned()), ip(1))
        .await;
    assert!(matches!(result, Err(AppError::Unauthorized)), "{result:?}");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn google_proof_is_404_without_google_sign_in(db: PgPool) {
    let (svc, _, _, _) = ada(&db).await;
    let result = svc
        .suspension_notice(SuspensionProof::Google("any".to_owned()), ip(1))
        .await;
    assert!(matches!(result, Err(AppError::NotFound)), "{result:?}");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn not_suspended_is_404(db: PgPool) {
    let (svc, _, _, _) = ada(&db).await;
    let tokens = login(&svc).await;
    for proof in [
        password(PASSWORD),
        SuspensionProof::RefreshToken(tokens.refresh_token),
    ] {
        let result = svc.suspension_notice(proof, ip(1)).await;
        assert!(matches!(result, Err(AppError::NotFound)), "{result:?}");
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn unverified_account_is_404(db: PgPool) {
    let (svc, _) = test_service(db);
    svc.register(input("ada@solaris.test", "ada"))
        .await
        .unwrap();
    let result = svc.suspension_notice(password(PASSWORD), ip(1)).await;
    assert!(matches!(result, Err(AppError::NotFound)), "{result:?}");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn lifted_or_ended_suspension_is_404(db: PgPool) {
    let (svc, _, clock, ada) = ada(&db).await;
    let lifted = suspension(&db, ada, "Lifted.", clock.now() - Duration::days(2), None).await;
    lift(&db, lifted, clock.now() - Duration::days(1)).await;
    suspension(
        &db,
        ada,
        "Ended.",
        clock.now() - Duration::days(9),
        Some(clock.now() - Duration::days(2)),
    )
    .await;
    // Not started yet either.
    suspension(&db, ada, "Later.", clock.now() + Duration::days(1), None).await;

    let result = svc.suspension_notice(password(PASSWORD), ip(1)).await;
    assert!(matches!(result, Err(AppError::NotFound)), "{result:?}");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn indefinite_suspension_has_null_end(db: PgPool) {
    let (svc, _, clock, ada) = ada(&db).await;
    common::suspend(&db, ada.0).await;
    // `common::suspend` starts at the database's `now()`; the fixed clock may be behind it.
    clock.advance(60);

    let notice = svc
        .suspension_notice(password(PASSWORD), ip(1))
        .await
        .unwrap();
    assert_eq!(notice.ends_at, None);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn failed_refresh_proofs_never_refuse_a_valid_one_from_the_same_address(db: PgPool) {
    // SR-07: the notice shares the refresh budget, charged only when the token is not valid.
    let (svc, _, clock, ada) = ada(&db).await;
    let tokens = login(&svc).await;
    suspension(&db, ada, "Spam.", clock.now() - Duration::minutes(1), None).await;
    for _ in 0..30 {
        let result = svc
            .suspension_notice(SuspensionProof::RefreshToken("nope".to_owned()), ip(9))
            .await;
        assert!(matches!(result, Err(AppError::Unauthorized)), "{result:?}");
    }
    svc.suspension_notice(SuspensionProof::RefreshToken(tokens.refresh_token), ip(9))
        .await
        .unwrap();
    let result = svc
        .suspension_notice(SuspensionProof::RefreshToken("nope".to_owned()), ip(9))
        .await;
    assert!(
        matches!(result, Err(AppError::RateLimited { .. })),
        "{result:?}"
    );
}
