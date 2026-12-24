//! Me, password change, username change and country (identity auth spec §6, §7.2; SEC-01,
//! SEC-64, SEC-ID-13; FR-05.10, #75).

mod common;

use common::*;
use identity::{
    DeleteAccountInput, IdentityService, Operator,
    config::Clock,
    mail::MemoryMailer,
    testing::{self, FixedClock, link_token, log_in, register_and_verify, subscribe, test_service},
};
use kernel::{Actor, AppError, DomainEvent, UserId};
use sqlx::PgPool;
use std::sync::Arc;

async fn ada(db: &PgPool) -> (IdentityService, Arc<MemoryMailer>, Actor) {
    let (svc, mailer) = test_service(db.clone());
    register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    let actor = log_in(&svc, "ada@solaris.test", PASSWORD).await;
    (svc, mailer, actor)
}

const NEW_PASSWORD: &str = "purple elephant dances quietly";

#[sqlx::test(migrations = "../../db/migrations")]
async fn me_returns_the_current_user(db: PgPool) {
    let (svc, _, actor) = ada(&db).await;
    let me = svc.me(&actor).await.unwrap();
    assert_eq!(me.id, actor.id.0);
    assert_eq!(me.email, "ada@solaris.test");
    assert_eq!(me.username, "ada");
    assert!(me.has_password);
    assert!(!me.google_linked);
    assert_eq!(me.passkey_count, 0);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn password_change_keeps_only_the_current_session(db: PgPool) {
    let (svc, mailer, _) = ada(&db).await;
    let a = svc
        .login(login_input("ada@solaris.test", PASSWORD))
        .await
        .unwrap();
    let b = svc
        .login(login_input("ada@solaris.test", PASSWORD))
        .await
        .unwrap();
    let actor_a = kernel::ActorResolver::resolve(&svc, &a.access_token)
        .await
        .unwrap();
    let mut events = subscribe(&svc);

    svc.change_password(&actor_a, PASSWORD.into(), NEW_PASSWORD.into())
        .await
        .unwrap();

    svc.refresh(&a.refresh_token, ip(1)).await.unwrap();
    assert!(matches!(
        svc.refresh(&b.refresh_token, ip(1)).await,
        Err(AppError::Unauthorized)
    ));
    match events.try_recv().unwrap() {
        DomainEvent::SessionsRevoked { user, sessions } => {
            assert_eq!(user, UserId(a.user.id));
            assert!(sessions.contains(&b.session));
            assert!(!sessions.contains(&a.session));
        }
        other => panic!("unexpected {other:?}"),
    }
    let mail = mailer.last_to("ada@solaris.test").unwrap();
    assert_eq!(mail.template, "changed");
    assert!(mail.text.contains("(Istanbul time, UTC+3)"));
    svc.login(login_input("ada@solaris.test", NEW_PASSWORD))
        .await
        .unwrap();
    assert!(
        svc.login(login_input("ada@solaris.test", PASSWORD))
            .await
            .is_err()
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn wrong_current_password_is_unauthorized(db: PgPool) {
    let (svc, _, actor) = ada(&db).await;
    let result = svc
        .change_password(
            &actor,
            "wrong horse battery staple".into(),
            NEW_PASSWORD.into(),
        )
        .await;
    assert!(matches!(result, Err(AppError::Unauthorized)));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn weak_new_password_is_validation(db: PgPool) {
    let (svc, _, actor) = ada(&db).await;
    let result = svc
        .change_password(&actor, PASSWORD.into(), "password123".into())
        .await;
    assert!(matches!(result, Err(AppError::Validation(_))));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn sixth_password_change_in_15_minutes_is_rate_limited(db: PgPool) {
    let (svc, _, actor) = ada(&db).await;
    for _ in 0..5 {
        let _ = svc
            .change_password(
                &actor,
                "wrong horse battery staple".into(),
                NEW_PASSWORD.into(),
            )
            .await;
    }
    let result = svc
        .change_password(&actor, PASSWORD.into(), NEW_PASSWORD.into())
        .await;
    assert!(matches!(result, Err(AppError::RateLimited { .. })));
}

// SR-01 (#254, ADR 0038): wrong current passwords count per session, so a session someone else
// holds cannot keep the owner from changing the password; a ceiling per account still bounds
// the guesses of many sessions.

async fn wrong_change(svc: &IdentityService, actor: &Actor) -> Result<(), AppError> {
    svc.change_password(
        actor,
        "wrong horse battery staple".into(),
        NEW_PASSWORD.into(),
    )
    .await
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn wrong_passwords_of_another_session_do_not_block_my_change(db: PgPool) {
    let (svc, _, ada) = ada(&db).await;
    let mallory = log_in(&svc, "ada@solaris.test", PASSWORD).await;
    for _ in 0..5 {
        let result = wrong_change(&svc, &mallory).await;
        assert!(matches!(result, Err(AppError::Unauthorized)), "{result:?}");
    }
    let result = wrong_change(&svc, &mallory).await;
    assert!(
        matches!(result, Err(AppError::RateLimited { .. })),
        "{result:?}"
    );

    svc.change_password(&ada, PASSWORD.into(), NEW_PASSWORD.into())
        .await
        .unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn wrong_passwords_of_many_sessions_reach_a_ceiling_per_account(db: PgPool) {
    let (svc, _, _) = ada(&db).await;
    // Five failures in each of ten sessions: under the per-session rule everywhere.
    for n in 0..10 {
        let session = log_in(&svc, "ada@solaris.test", PASSWORD).await;
        for _ in 0..5 {
            let result = wrong_change(&svc, &session).await;
            assert!(
                matches!(result, Err(AppError::Unauthorized)),
                "{n}: {result:?}"
            );
        }
    }
    let fresh = log_in(&svc, "ada@solaris.test", PASSWORD).await;
    let result = svc
        .change_password(&fresh, PASSWORD.into(), NEW_PASSWORD.into())
        .await;
    assert!(
        matches!(result, Err(AppError::RateLimited { .. })),
        "{result:?}"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn wrong_passwords_of_one_session_share_one_budget_across_change_and_deletion(db: PgPool) {
    // One session gets five wrong passwords in 15 minutes in all, so it alone never reaches the
    // account's ceiling.
    let (svc, _, ada) = ada(&db).await;
    for _ in 0..3 {
        let result = wrong_change(&svc, &ada).await;
        assert!(matches!(result, Err(AppError::Unauthorized)), "{result:?}");
    }
    for _ in 0..2 {
        let wrong = DeleteAccountInput {
            password: Some("wrong horse battery staple".to_owned()),
            google_id_token: None,
        };
        let result = svc.delete_account(&ada, wrong).await;
        assert!(matches!(result, Err(AppError::Validation(_))), "{result:?}");
    }
    let result = svc
        .change_password(&ada, PASSWORD.into(), NEW_PASSWORD.into())
        .await;
    assert!(
        matches!(result, Err(AppError::RateLimited { .. })),
        "{result:?}"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn sixth_password_change_of_an_account_in_15_minutes_is_rate_limited(db: PgPool) {
    // Changes with the right password stay limited per account (each one mails E-04).
    let (svc, _, ada) = ada(&db).await;
    let passwords = [PASSWORD, NEW_PASSWORD];
    for n in 0..5 {
        svc.change_password(&ada, passwords[n % 2].into(), passwords[(n + 1) % 2].into())
            .await
            .unwrap();
    }
    let result = svc
        .change_password(&ada, NEW_PASSWORD.into(), PASSWORD.into())
        .await;
    assert!(
        matches!(result, Err(AppError::RateLimited { .. })),
        "{result:?}"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn username_change_frees_the_old_name(db: PgPool) {
    let (svc, mailer, actor) = ada(&db).await;
    let me = svc.change_username(&actor, "Lovelace").await.unwrap();
    assert_eq!(me.username, "lovelace");
    register_and_verify(&svc, &mailer, "other@solaris.test", "ada", PASSWORD).await;
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn username_change_to_a_taken_name_is_conflict(db: PgPool) {
    let (svc, mailer, actor) = ada(&db).await;
    register_and_verify(&svc, &mailer, "baran@solaris.test", "baran", PASSWORD).await;
    let result = svc.change_username(&actor, "baran").await;
    assert!(matches!(result, Err(AppError::Conflict(_))));
    // Changing to your own name is fine.
    svc.change_username(&actor, "ada").await.unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn invalid_or_reserved_username_is_validation(db: PgPool) {
    let (svc, _, actor) = ada(&db).await;
    for bad in ["a", "admin", "ada-1"] {
        assert!(matches!(
            svc.change_username(&actor, bad).await,
            Err(AppError::Validation(_))
        ));
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn sixth_username_change_in_a_day_is_rate_limited(db: PgPool) {
    let (svc, _, actor) = ada(&db).await;
    for n in 0..5 {
        svc.change_username(&actor, &format!("ada_{n}"))
            .await
            .unwrap();
    }
    let result = svc.change_username(&actor, "ada_5").await;
    assert!(matches!(result, Err(AppError::RateLimited { .. })));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn password_change_is_all_or_nothing(db: PgPool) {
    // If ending the other sessions fails, the password must not change either: otherwise a
    // stolen session would survive the change (SEC-64).
    let (svc, _, actor) = ada(&db).await;
    // A second device whose session the change must end.
    svc.login(login_input("ada@solaris.test", PASSWORD))
        .await
        .unwrap();
    sqlx::query(
        "CREATE FUNCTION identity.fail_session_update() RETURNS trigger
         LANGUAGE plpgsql SET search_path = '' AS $$
         BEGIN RAISE EXCEPTION 'session update refused'; END $$",
    )
    .execute(&db)
    .await
    .unwrap();
    sqlx::query(
        "CREATE TRIGGER fail_session_update BEFORE UPDATE ON identity.sessions
         FOR EACH ROW EXECUTE FUNCTION identity.fail_session_update()",
    )
    .execute(&db)
    .await
    .unwrap();

    let result = svc
        .change_password(&actor, PASSWORD.into(), NEW_PASSWORD.into())
        .await;
    assert!(result.is_err());
    svc.login(login_input("ada@solaris.test", PASSWORD))
        .await
        .unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_new_account_starts_in_turkey(db: PgPool) {
    // Register takes no country (#75, UC-05.1): every account starts with TR.
    let (svc, _, actor) = ada(&db).await;
    assert_eq!(svc.me(&actor).await.unwrap().country, "TR");
    let tokens = svc
        .login(login_input("ada@solaris.test", PASSWORD))
        .await
        .unwrap();
    assert_eq!(tokens.user.country, "TR");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn country_change_is_returned_and_kept_after_a_new_login(db: PgPool) {
    let (svc, _, actor) = ada(&db).await;

    let me = svc.change_country(&actor, " de ").await.unwrap();

    assert_eq!(me.country, "DE");
    assert_eq!(svc.me(&actor).await.unwrap().country, "DE");
    // FR-05.10: the choice holds after logging out and in again, on any device.
    svc.logout_all(&actor).await.unwrap();
    let tokens = svc
        .login(login_input("ada@solaris.test", PASSWORD))
        .await
        .unwrap();
    assert_eq!(tokens.user.country, "DE");
    let refreshed = svc.refresh(&tokens.refresh_token, ip(1)).await.unwrap();
    assert_eq!(refreshed.user.country, "DE");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn invalid_country_is_validation_and_changes_nothing(db: PgPool) {
    let (svc, _, actor) = ada(&db).await;
    svc.change_country(&actor, "GB").await.unwrap();
    for bad in ["BR", "XX", "gbr", ""] {
        assert!(
            matches!(
                svc.change_country(&actor, bad).await,
                Err(AppError::Validation(_))
            ),
            "{bad:?}"
        );
    }
    assert_eq!(svc.me(&actor).await.unwrap().country, "GB");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_country_can_be_changed_freely(db: PgPool) {
    // No rate limit on the country (decided on #86).
    let (svc, _, actor) = ada(&db).await;
    for n in 0..40 {
        let code = if n % 2 == 0 { "DE" } else { "FR" };
        svc.change_country(&actor, code).await.unwrap();
    }
}

// --- password_changed_at (BG-ID-05, W-ACCOUNT-01, M-ACCOUNT-01) ------------------------------

/// A service on a fixed clock, and the clock.
fn clocked(db: &PgPool) -> (IdentityService, Arc<MemoryMailer>, FixedClock) {
    let clock = FixedClock::default();
    let (svc, mailer) = test_service(db.clone());
    (svc.with_clock(Arc::new(clock.clone())), mailer, clock)
}

/// `now` as the database keeps it (microseconds).
fn stored(now: time::OffsetDateTime) -> Option<time::OffsetDateTime> {
    now.replace_nanosecond(now.nanosecond() / 1000 * 1000).ok()
}

async fn password_changed_at(db: &PgPool, user: UserId) -> Option<time::OffsetDateTime> {
    sqlx::query_scalar("SELECT password_changed_at FROM identity.users WHERE id = $1")
        .bind(user.0)
        .fetch_one(db)
        .await
        .unwrap()
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn register_sets_password_changed_at(db: PgPool) {
    let (svc, mailer, clock) = clocked(&db);
    register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    let actor = log_in(&svc, "ada@solaris.test", PASSWORD).await;
    assert_eq!(
        svc.me(&actor).await.unwrap().password_changed_at,
        stored(clock.now())
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn change_and_reset_move_it(db: PgPool) {
    let (svc, mailer, clock) = clocked(&db);
    let ada = register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    let actor = log_in(&svc, "ada@solaris.test", PASSWORD).await;

    clock.advance(3600);
    svc.change_password(&actor, PASSWORD.into(), NEW_PASSWORD.into())
        .await
        .unwrap();
    assert_eq!(password_changed_at(&db, ada).await, stored(clock.now()));

    clock.advance(3600);
    svc.forgot_password("ada@solaris.test", ip(1))
        .await
        .unwrap();
    let mail = mailer
        .sent()
        .into_iter()
        .rfind(|mail| mail.template == "reset")
        .expect("a reset mail");
    svc.reset_password(&link_token(&mail), PASSWORD.into(), ip(1))
        .await
        .unwrap();
    assert_eq!(password_changed_at(&db, ada).await, stored(clock.now()));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn login_rehash_does_not_move_it(db: PgPool) {
    use argon2::{Algorithm, Argon2, Params, PasswordHasher, Version};

    let (svc, mailer, clock) = clocked(&db);
    let ada = register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    let set_at = password_changed_at(&db, ada).await;
    assert!(set_at.is_some());
    let weak = Argon2::new(
        Algorithm::Argon2id,
        Version::V0x13,
        Params::new(4096, 3, 1, None).unwrap(),
    )
    .hash_password(PASSWORD.as_bytes())
    .unwrap()
    .to_string();
    sqlx::query("UPDATE identity.users SET password_hash = $2 WHERE id = $1")
        .bind(ada.0)
        .bind(&weak)
        .execute(&db)
        .await
        .unwrap();

    clock.advance(3600);
    log_in(&svc, "ada@solaris.test", PASSWORD).await;

    let rehashed: String =
        sqlx::query_scalar("SELECT password_hash FROM identity.users WHERE id = $1")
            .bind(ada.0)
            .fetch_one(&db)
            .await
            .unwrap();
    assert_ne!(rehashed, weak, "the login rehashed the password");
    assert_eq!(password_changed_at(&db, ada).await, set_at);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn google_only_account_has_null(db: PgPool) {
    let (svc, _) = test_service(db.clone());
    // A verified account without a password, as a first Google sign-in makes.
    let user = testing::user(&db).await;
    let actor = Actor {
        id: user,
        role: kernel::Role::User,
        session: kernel::SessionId(uuid::Uuid::now_v7()),
    };
    let me = svc.me(&actor).await.unwrap();
    assert!(!me.has_password);
    assert_eq!(me.password_changed_at, None);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn demo_passwords_set_it(db: PgPool) {
    let user = testing::user(&db).await;
    assert_eq!(password_changed_at(&db, user).await, None);
    let before = time::OffsetDateTime::now_utc();

    let operator = Operator::new(db.clone());
    let hash = operator.demo_password_hash(PASSWORD).await.unwrap();
    let mut conn = db.acquire().await.unwrap();
    Operator::set_demo_passwords(&mut conn, &[user], &hash)
        .await
        .unwrap();

    let set_at = password_changed_at(&db, user).await.expect("set");
    assert!(set_at >= before - time::Duration::seconds(1));
}
