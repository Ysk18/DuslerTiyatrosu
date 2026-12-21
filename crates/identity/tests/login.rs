//! Login with e-mail and password (identity auth spec §6, §7, §8.2; SEC-10, SEC-30, SEC-61,
//! SEC-65).

mod common;

use argon2::{Algorithm, Argon2, Params, Version, password_hash::PasswordHasher};
use common::*;
use identity::testing::{register_and_verify, test_service};
use kernel::{AppError, Role};
use sqlx::PgPool;

async fn verified(db: &PgPool) -> (identity::IdentityService, kernel::UserId) {
    let (svc, mailer) = test_service(db.clone());
    let id = register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    (svc, id)
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn login_returns_tokens_for_a_verified_user(db: PgPool) {
    let (svc, id) = verified(&db).await;
    let tokens = svc
        .login(login_input("Ada@Solaris.test", PASSWORD))
        .await
        .unwrap();

    assert_eq!(tokens.expires_in, 900);
    assert_eq!(tokens.refresh_token.len(), 43);
    assert_eq!(tokens.user.id, id.0);
    assert_eq!(tokens.user.username, "ada");
    assert_eq!(tokens.user.role, identity::UserRole::User);
    assert!(tokens.user.has_password);
    let sessions: i64 =
        sqlx::query_scalar("SELECT count(*) FROM identity.sessions WHERE user_id = $1")
            .bind(id.0)
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(sessions, 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn wrong_password_is_unauthorized(db: PgPool) {
    let (svc, _) = verified(&db).await;
    let result = svc
        .login(login_input(
            "ada@solaris.test",
            "wrong horse battery staple",
        ))
        .await;
    assert!(
        matches!(result, Err(AppError::Unauthorized)),
        "{:?}",
        result.err()
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn unknown_email_is_unauthorized_with_the_same_message(db: PgPool) {
    let (svc, _) = verified(&db).await;
    let unknown = svc
        .login(login_input("nobody@solaris.test", PASSWORD))
        .await
        .unwrap_err();
    let wrong = svc
        .login(login_input(
            "ada@solaris.test",
            "wrong horse battery staple",
        ))
        .await
        .unwrap_err();
    assert!(matches!(unknown, AppError::Unauthorized));
    assert_eq!(unknown.to_string(), wrong.to_string());
    let malformed = svc
        .login(login_input("not-an-email", PASSWORD))
        .await
        .unwrap_err();
    assert!(matches!(malformed, AppError::Unauthorized));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn google_only_account_cannot_log_in_with_a_password(db: PgPool) {
    let (svc, id) = verified(&db).await;
    sqlx::query("UPDATE identity.users SET password_hash = NULL WHERE id = $1")
        .bind(id.0)
        .execute(&db)
        .await
        .unwrap();
    let result = svc.login(login_input("ada@solaris.test", PASSWORD)).await;
    assert!(matches!(result, Err(AppError::Unauthorized)));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn unverified_user_gets_email_not_verified(db: PgPool) {
    let (svc, _) = test_service(db.clone());
    register(&svc, "ada@solaris.test", "ada").await;
    let result = svc.login(login_input("ada@solaris.test", PASSWORD)).await;
    assert!(matches!(result, Err(AppError::EmailNotVerified)));
    // A wrong password never learns that the account is unverified.
    let result = svc
        .login(login_input(
            "ada@solaris.test",
            "wrong horse battery staple",
        ))
        .await;
    assert!(matches!(result, Err(AppError::Unauthorized)));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn suspended_user_gets_account_suspended(db: PgPool) {
    let (svc, id) = verified(&db).await;
    suspend(&db, id.0).await;
    let result = svc.login(login_input("ada@solaris.test", PASSWORD)).await;
    assert!(matches!(result, Err(AppError::AccountSuspended)));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn login_rehashes_outdated_hashes(db: PgPool) {
    let (svc, id) = verified(&db).await;
    let weak = Argon2::new(
        Algorithm::Argon2id,
        Version::V0x13,
        Params::new(4096, 3, 1, None).unwrap(),
    )
    .hash_password(PASSWORD.as_bytes())
    .unwrap()
    .to_string();
    sqlx::query("UPDATE identity.users SET password_hash = $2 WHERE id = $1")
        .bind(id.0)
        .bind(&weak)
        .execute(&db)
        .await
        .unwrap();

    svc.login(login_input("ada@solaris.test", PASSWORD))
        .await
        .unwrap();

    let stored: String =
        sqlx::query_scalar("SELECT password_hash FROM identity.users WHERE id = $1")
            .bind(id.0)
            .fetch_one(&db)
            .await
            .unwrap();
    assert!(
        stored.starts_with("$argon2id$v=19$m=19456,t=2,p=1$"),
        "{stored}"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn successful_logins_from_one_address_are_not_limited(db: PgPool) {
    // SR-07 (#260): a classroom behind one address logs in; only failures count per IP.
    let (svc, _) = verified(&db).await;
    for _ in 0..31 {
        svc.login(login_input("ada@solaris.test", PASSWORD))
            .await
            .unwrap();
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn thirty_failed_logins_in_a_minute_limit_the_address(db: PgPool) {
    // SR-07 (#260): failures still count per IP, over any e-mail (password spraying).
    let (svc, _) = verified(&db).await;
    for n in 0..30 {
        let result = svc
            .login(login_input(&format!("nobody{n}@solaris.test"), PASSWORD))
            .await
            .map(|_| ());
        assert!(
            matches!(result, Err(AppError::Unauthorized)),
            "{n}: {result:?}"
        );
    }
    let result = svc
        .login(login_input("ada@solaris.test", PASSWORD))
        .await
        .map(|_| ());
    assert!(
        matches!(result, Err(AppError::RateLimited { .. })),
        "{result:?}"
    );
    let mut elsewhere = login_input("ada@solaris.test", PASSWORD);
    elsewhere.ip = ip(2);
    svc.login(elsewhere).await.unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn failed_logins_from_one_ipv6_64_share_one_budget(db: PgPool) {
    // SR-35 (#288): rotating addresses inside one /64 does not give a fresh failure budget.
    let (svc, _) = verified(&db).await;
    let v6 = |host: u16| std::net::IpAddr::from([0x2001, 0xdb8, 1, 2, 0, 0, 0, host]);
    for n in 0..30u16 {
        let mut input = login_input(&format!("nobody{n}@solaris.test"), PASSWORD);
        input.ip = v6(n + 1);
        assert!(matches!(
            svc.login(input).await,
            Err(AppError::Unauthorized)
        ));
    }
    let mut next = login_input("ada@solaris.test", PASSWORD);
    next.ip = v6(0xffff);
    let result = svc.login(next).await.map(|_| ());
    assert!(
        matches!(result, Err(AppError::RateLimited { .. })),
        "{result:?}"
    );
    // IPv4 keeps one budget per address.
    svc.login(login_input("ada@solaris.test", PASSWORD))
        .await
        .unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn five_failures_throttle_that_email_from_that_address_only(db: PgPool) {
    // SR-10 (#263): the failure rule is keyed by e-mail and client address together, so someone
    // else's failures do not keep the owner out (ADR 0035).
    let (svc, mailer) = test_service(db.clone());
    register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    register_and_verify(&svc, &mailer, "baran@solaris.test", "baran", PASSWORD).await;
    let from = |email: &str, password: &str, last: u8| {
        let mut input = login_input(email, password);
        input.ip = ip(last);
        input
    };
    for _ in 0..5 {
        let result = svc
            .login(from("ada@solaris.test", "wrong horse battery staple", 100))
            .await;
        assert!(matches!(result, Err(AppError::Unauthorized)));
    }
    // From that address the e-mail is throttled, even with the right password.
    let result = svc
        .login(from("ada@solaris.test", PASSWORD, 100))
        .await
        .map(|_| ());
    assert!(
        matches!(result, Err(AppError::RateLimited { .. })),
        "{result:?}"
    );
    // The owner's correct password from another address goes through.
    svc.login(from("ada@solaris.test", PASSWORD, 200))
        .await
        .unwrap();
    // Another e-mail from the throttled address goes through too.
    svc.login(from("baran@solaris.test", PASSWORD, 100))
        .await
        .unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn fifty_failures_from_many_addresses_throttle_the_email_everywhere(db: PgPool) {
    // SR-10 (#263): the cross-address ceiling, 50 failures an hour per e-mail.
    let (svc, mailer) = test_service(db.clone());
    register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    register_and_verify(&svc, &mailer, "baran@solaris.test", "baran", PASSWORD).await;
    for n in 0..50u8 {
        let mut input = login_input("ada@solaris.test", "wrong horse battery staple");
        // Five failures from each of ten addresses: under the per-address rule everywhere.
        input.ip = ip(100 + n / 5);
        let result = svc.login(input).await.map(|_| ());
        assert!(
            matches!(result, Err(AppError::Unauthorized)),
            "{n}: {result:?}"
        );
    }
    let mut fresh = login_input("ada@solaris.test", PASSWORD);
    fresh.ip = ip(250);
    let result = svc.login(fresh).await.map(|_| ());
    assert!(
        matches!(result, Err(AppError::RateLimited { .. })),
        "{result:?}"
    );
    let mut other = login_input("baran@solaris.test", PASSWORD);
    other.ip = ip(250);
    svc.login(other).await.unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn successful_logins_do_not_consume_the_failure_budget(db: PgPool) {
    let (svc, _) = verified(&db).await;
    for n in 0..8u8 {
        let mut input = login_input("ada@solaris.test", PASSWORD);
        input.ip = ip(n);
        svc.login(input).await.unwrap();
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn staff_role_is_in_the_profile(db: PgPool) {
    let (svc, id) = verified(&db).await;
    sqlx::query("UPDATE identity.users SET role = 'moderator' WHERE id = $1")
        .bind(id.0)
        .execute(&db)
        .await
        .unwrap();
    let tokens = svc
        .login(login_input("ada@solaris.test", PASSWORD))
        .await
        .unwrap();
    assert_eq!(tokens.user.role, identity::UserRole::Moderator);
    assert_eq!(Role::from(tokens.user.role), Role::Moderator);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn malformed_emails_do_not_create_limiter_keys(db: PgPool) {
    // A huge unparsable "e-mail" must not become a per-e-mail key (memory exhaustion).
    let (svc, _) = verified(&db).await;
    let junk = "x".repeat(100_000);
    let result = svc.login(login_input(&junk, PASSWORD)).await;
    assert!(matches!(result, Err(AppError::Unauthorized)));
    assert_eq!(
        svc.limits()
            .tracked_keys(identity::Rule::LoginFailuresPerEmail),
        0
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn concurrent_wrong_passwords_never_exceed_the_failure_limit(db: PgPool) {
    // #69: every attempt peeked before any failure was counted, so ten parallel guesses were all
    // verified. Counting comes before verifying now (throttle only, SEC-61).
    let (svc, _) = verified(&db).await;
    let mut attempts = tokio::task::JoinSet::new();
    for _ in 0..10 {
        let svc = svc.clone();
        attempts.spawn(async move {
            let mut input = login_input("ada@solaris.test", "wrong horse battery staple");
            // One address: the per-address rule is the one ten parallel guesses meet first.
            input.ip = ip(150);
            svc.login(input).await
        });
    }
    let (mut verified_guesses, mut throttled) = (0, 0);
    while let Some(result) = attempts.join_next().await {
        match result.unwrap() {
            Err(AppError::Unauthorized) => verified_guesses += 1,
            Err(AppError::RateLimited { .. }) => throttled += 1,
            other => panic!("unexpected {:?}", other.map(|tokens| tokens.session)),
        }
    }
    assert_eq!((verified_guesses, throttled), (5, 5));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_login_rehash_never_undoes_a_concurrent_password_change(db: PgPool) {
    // Review: the rehash after a good login overwrote the hash unconditionally, so a reset that
    // committed in between was undone and the old password worked again.
    let (svc, id) = verified(&db).await;
    let weak = Argon2::new(
        Algorithm::Argon2id,
        Version::V0x13,
        Params::new(4096, 3, 1, None).unwrap(),
    )
    .hash_password(PASSWORD.as_bytes())
    .unwrap()
    .to_string();
    sqlx::query("UPDATE identity.users SET password_hash = $2 WHERE id = $1")
        .bind(id.0)
        .bind(&weak)
        .execute(&db)
        .await
        .unwrap();
    // A reset in flight: the new hash is written but not committed yet.
    let reset_hash = Argon2::default()
        .hash_password(b"purple elephant dances quietly")
        .unwrap()
        .to_string();
    let mut reset = db.begin().await.unwrap();
    sqlx::query("UPDATE identity.users SET password_hash = $2 WHERE id = $1")
        .bind(id.0)
        .bind(&reset_hash)
        .execute(&mut *reset)
        .await
        .unwrap();
    let login = tokio::spawn({
        let svc = svc.clone();
        async move { svc.login(login_input("ada@solaris.test", PASSWORD)).await }
    });
    wait_for_lock_waiters(&db, 1).await;
    reset.commit().await.unwrap();

    let result = login.await.unwrap();
    assert!(
        matches!(result, Err(AppError::Unauthorized)),
        "{:?}",
        result.map(|tokens| tokens.session)
    );
    let stored: String =
        sqlx::query_scalar("SELECT password_hash FROM identity.users WHERE id = $1")
            .bind(id.0)
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(stored, reset_hash, "the reset's hash was kept");
}
