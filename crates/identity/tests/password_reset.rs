//! Password forgot / reset (identity auth spec §8.5, §12, §13; SEC-30, SEC-64, SEC-66, SEC-69,
//! SEC-ID-07).

mod common;

use std::sync::Arc;

use common::*;
use identity::{
    IdentityService,
    mail::{Mail, MemoryMailer},
    testing::{
        FixedClock, google_sign_in, google_test_service, google_token, link_token, log_in,
        register_and_verify, service_with_mailer, subscribe, test_service,
    },
};
use kernel::{AppError, DomainEvent, UserId};
use sqlx::PgPool;

const NEW_PASSWORD: &str = "purple elephant dances quietly";

async fn ada(db: &PgPool) -> (IdentityService, Arc<MemoryMailer>, UserId) {
    let (svc, mailer) = test_service(db.clone());
    let id = register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    (svc, mailer, id)
}

fn reset_mails(mailer: &MemoryMailer) -> Vec<Mail> {
    mailer
        .sent()
        .into_iter()
        .filter(|mail| mail.template == "reset")
        .collect()
}

/// Asks for a link and returns its token.
async fn forgot(svc: &IdentityService, mailer: &MemoryMailer) -> String {
    svc.forgot_password("ada@solaris.test", ip(1))
        .await
        .unwrap();
    link_token(reset_mails(mailer).last().expect("a reset mail"))
}

fn assert_validation(result: Result<(), AppError>) {
    assert!(matches!(result, Err(AppError::Validation(_))), "{result:?}");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn forgot_sends_a_30_minute_reset_link(db: PgPool) {
    let (svc, mailer, _) = ada(&db).await;
    svc.forgot_password(" ADA@solaris.test ", ip(1))
        .await
        .unwrap();

    let mail = mailer.last_to("ada@solaris.test").unwrap();
    assert_eq!(mail.template, "reset");
    assert_eq!(mail.subject, "Reset your Solaris password");
    assert!(mail.text.contains("Hi ada,"));
    assert!(
        mail.text
            .contains("http://localhost:8080/reset-password#token=")
    );
    assert!(mail.text.contains("The link works for 30 minutes"));
    assert_eq!(link_token(&mail).len(), 43);
    assert!(!mail.html.unwrap().contains("{{"));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn reset_sets_the_new_password_and_sends_the_changed_notice(db: PgPool) {
    let (svc, mailer, _) = ada(&db).await;
    let token = forgot(&svc, &mailer).await;

    svc.reset_password(&token, NEW_PASSWORD.into(), ip(1))
        .await
        .unwrap();

    svc.login(login_input("ada@solaris.test", NEW_PASSWORD))
        .await
        .unwrap();
    assert!(matches!(
        svc.login(login_input("ada@solaris.test", PASSWORD)).await,
        Err(AppError::Unauthorized)
    ));
    let mail = mailer.last_to("ada@solaris.test").unwrap();
    assert_eq!(mail.template, "changed");
    assert!(mail.text.contains("(Istanbul time, UTC+3)"));
    assert!(mail.text.contains("http://localhost:8080/forgot-password"));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn forgot_for_unknown_email_is_ok_and_sends_nothing(db: PgPool) {
    let (svc, mailer, _) = ada(&db).await;
    let before = mailer.sent().len();
    svc.forgot_password("nobody@solaris.test", ip(1))
        .await
        .unwrap();
    assert_eq!(mailer.sent().len(), before);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn malformed_email_on_forgot_is_validation(db: PgPool) {
    let (svc, _, _) = ada(&db).await;
    assert_validation(svc.forgot_password("not-an-email", ip(1)).await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_used_link_is_rejected(db: PgPool) {
    let (svc, mailer, _) = ada(&db).await;
    let token = forgot(&svc, &mailer).await;
    svc.reset_password(&token, NEW_PASSWORD.into(), ip(1))
        .await
        .unwrap();
    assert_validation(
        svc.reset_password(&token, "another quite long passphrase".into(), ip(1))
            .await,
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_expired_link_is_rejected(db: PgPool) {
    let (svc, mailer) = test_service(db.clone());
    let clock = FixedClock::default();
    let svc = svc.with_clock(Arc::new(clock.clone()));
    register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    let token = forgot(&svc, &mailer).await;

    clock.advance(30 * 60 + 1);
    assert_validation(svc.reset_password(&token, NEW_PASSWORD.into(), ip(1)).await);
    svc.login(login_input("ada@solaris.test", PASSWORD))
        .await
        .unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_link_works_until_30_minutes(db: PgPool) {
    let (svc, mailer) = test_service(db.clone());
    let clock = FixedClock::default();
    let svc = svc.with_clock(Arc::new(clock.clone()));
    register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    let token = forgot(&svc, &mailer).await;

    clock.advance(30 * 60 - 1);
    svc.reset_password(&token, NEW_PASSWORD.into(), ip(1))
        .await
        .unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_new_link_replaces_the_older_one(db: PgPool) {
    let (svc, mailer, _) = ada(&db).await;
    let old = forgot(&svc, &mailer).await;
    let new = forgot(&svc, &mailer).await;
    assert_ne!(old, new);

    assert_validation(svc.reset_password(&old, NEW_PASSWORD.into(), ip(1)).await);
    svc.reset_password(&new, NEW_PASSWORD.into(), ip(1))
        .await
        .unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn unknown_link_is_rejected(db: PgPool) {
    let (svc, _, _) = ada(&db).await;
    assert_validation(svc.reset_password("nope", NEW_PASSWORD.into(), ip(1)).await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_verification_link_is_not_a_reset_link(db: PgPool) {
    let (svc, mailer) = test_service(db.clone());
    register(&svc, "ada@solaris.test", "ada").await;
    let verify = link_token(&mailer.last_to("ada@solaris.test").unwrap());
    assert_validation(
        svc.reset_password(&verify, NEW_PASSWORD.into(), ip(1))
            .await,
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn weak_password_keeps_the_link_usable(db: PgPool) {
    let (svc, mailer, _) = ada(&db).await;
    let token = forgot(&svc, &mailer).await;

    for weak in ["short", "password123", "adaadaadaada"] {
        assert_validation(svc.reset_password(&token, weak.into(), ip(1)).await);
    }
    svc.reset_password(&token, NEW_PASSWORD.into(), ip(1))
        .await
        .unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn reset_revokes_every_session_and_publishes_once(db: PgPool) {
    let (svc, mailer, id) = ada(&db).await;
    let a = svc
        .login(login_input("ada@solaris.test", PASSWORD))
        .await
        .unwrap();
    let b = svc
        .login(login_input("ada@solaris.test", PASSWORD))
        .await
        .unwrap();
    let token = forgot(&svc, &mailer).await;
    let mut events = subscribe(&svc);

    svc.reset_password(&token, NEW_PASSWORD.into(), ip(1))
        .await
        .unwrap();

    for tokens in [&a, &b] {
        assert!(matches!(
            svc.refresh(&tokens.refresh_token, ip(1)).await,
            Err(AppError::Unauthorized)
        ));
        assert!(matches!(
            kernel::ActorResolver::resolve(&svc, &tokens.access_token).await,
            Err(AppError::Unauthorized)
        ));
    }
    match events.try_recv().unwrap() {
        DomainEvent::SessionsRevoked { user, mut sessions } => {
            assert_eq!(user, id);
            sessions.sort();
            let mut expected = vec![a.session, b.session];
            expected.sort();
            assert_eq!(sessions, expected);
        }
        other => panic!("unexpected {other:?}"),
    }
    assert!(events.try_recv().is_err());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn reset_is_all_or_nothing(db: PgPool) {
    // If ending the sessions fails, the password and the link stay as they were (SEC-64).
    let (svc, mailer, _) = ada(&db).await;
    svc.login(login_input("ada@solaris.test", PASSWORD))
        .await
        .unwrap();
    let token = forgot(&svc, &mailer).await;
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

    assert!(
        svc.reset_password(&token, NEW_PASSWORD.into(), ip(1))
            .await
            .is_err()
    );
    sqlx::query("DROP TRIGGER fail_session_update ON identity.sessions")
        .execute(&db)
        .await
        .unwrap();
    svc.login(login_input("ada@solaris.test", PASSWORD))
        .await
        .unwrap();
    svc.reset_password(&token, NEW_PASSWORD.into(), ip(1))
        .await
        .unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn google_only_account_sets_a_password(db: PgPool) {
    let (svc, mailer, id) = ada(&db).await;
    sqlx::query("UPDATE identity.users SET password_hash = NULL WHERE id = $1")
        .bind(id.0)
        .execute(&db)
        .await
        .unwrap();
    let token = forgot(&svc, &mailer).await;

    svc.reset_password(&token, NEW_PASSWORD.into(), ip(1))
        .await
        .unwrap();

    let tokens = svc
        .login(login_input("ada@solaris.test", NEW_PASSWORD))
        .await
        .unwrap();
    assert!(tokens.user.has_password);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn reset_removes_the_google_link_with_the_sessions(db: PgPool) {
    // SR-01 (#254, ADR 0038): a link someone else made would otherwise outlive the reset, and
    // their Google account would sign in again at once.
    let (svc, mailer, keys) = google_test_service(db.clone());
    register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    let mallory = log_in(&svc, "ada@solaris.test", PASSWORD).await;
    svc.link_google(
        &mallory,
        &google_token(&keys, "google-mallory", "mallory@gmail.test"),
    )
    .await
    .unwrap();
    let token = forgot(&svc, &mailer).await;

    svc.reset_password(&token, NEW_PASSWORD.into(), ip(1))
        .await
        .unwrap();

    let links: i64 = sqlx::query_scalar("SELECT count(*) FROM identity.oauth_identities")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(links, 0);
    assert!(matches!(
        svc.ensure_session_active(&mallory).await,
        Err(AppError::Unauthorized)
    ));
    let result = google_sign_in(&svc, &keys, "google-mallory", "mallory@gmail.test").await;
    assert!(matches!(result, Err(AppError::Conflict(_))), "{result:?}");
    let tokens = svc
        .login(login_input("ada@solaris.test", NEW_PASSWORD))
        .await
        .unwrap();
    assert!(!tokens.user.google_linked);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn reset_verifies_an_unverified_account(db: PgPool) {
    // The link reached the inbox, which proves the address as the verification link does.
    let (svc, mailer) = test_service(db.clone());
    register(&svc, "ada@solaris.test", "ada").await;
    let token = forgot(&svc, &mailer).await;

    svc.reset_password(&token, NEW_PASSWORD.into(), ip(1))
        .await
        .unwrap();

    assert!(is_verified(&db, "ada@solaris.test").await);
    svc.login(login_input("ada@solaris.test", NEW_PASSWORD))
        .await
        .unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn forgot_over_the_email_limit_is_silent(db: PgPool) {
    let (svc, mailer, _) = ada(&db).await;
    for n in 0..4u8 {
        svc.forgot_password("ada@solaris.test", ip(20 + n))
            .await
            .unwrap();
    }
    assert_eq!(reset_mails(&mailer).len(), 3);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn forgot_over_the_ip_limit_is_rate_limited(db: PgPool) {
    // SR-07 (#260): 30 an hour per IP, and a per-IP refusal says so (`429`); only the per-e-mail
    // budget stays silent.
    let (svc, mailer, _) = ada(&db).await;
    for n in 0..30 {
        svc.forgot_password(&format!("nobody{n}@solaris.test"), ip(7))
            .await
            .unwrap();
    }
    let result = svc.forgot_password("ada@solaris.test", ip(7)).await;
    assert!(
        matches!(result, Err(AppError::RateLimited { .. })),
        "{result:?}"
    );
    assert!(reset_mails(&mailer).is_empty());
    svc.forgot_password("ada@solaris.test", ip(8))
        .await
        .unwrap();
    assert_eq!(reset_mails(&mailer).len(), 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn thirty_first_reset_in_a_minute_from_one_ip_is_rate_limited(db: PgPool) {
    let (svc, _, _) = ada(&db).await;
    for _ in 0..30 {
        assert_validation(svc.reset_password("nope", NEW_PASSWORD.into(), ip(9)).await);
    }
    let result = svc.reset_password("nope", NEW_PASSWORD.into(), ip(9)).await;
    assert!(
        matches!(result, Err(AppError::RateLimited { .. })),
        "{result:?}"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn concurrent_resets_with_one_token_succeed_once(db: PgPool) {
    let (svc, mailer, _) = ada(&db).await;
    let token = forgot(&svc, &mailer).await;
    let (a, b) = tokio::join!(
        svc.reset_password(&token, NEW_PASSWORD.into(), ip(1)),
        svc.reset_password(&token, "another quite long passphrase".into(), ip(2)),
    );
    let ok = [&a, &b].iter().filter(|result| result.is_ok()).count();
    assert_eq!(ok, 1, "{a:?} {b:?}");
    assert!(
        [a, b]
            .into_iter()
            .any(|r| matches!(r, Err(AppError::Validation(_))))
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
#[tracing_test::traced_test]
async fn forgot_answers_as_usual_when_the_mail_service_is_down(db: PgPool) {
    let mailer = Arc::new(MemoryMailer::default());
    let svc = service_with_mailer(db.clone(), mailer.clone());
    register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    mailer.set_down(true);

    svc.forgot_password("ada@solaris.test", ip(1))
        .await
        .unwrap();

    assert!(logs_contain("mail not sent"));
    assert!(logs_contain("template=\"reset\""));
    assert!(!logs_contain("token="));
    assert!(!logs_contain("ada@solaris.test"));

    // Once the service is back, a new link works.
    mailer.set_down(false);
    let token = forgot(&svc, &mailer).await;
    svc.reset_password(&token, NEW_PASSWORD.into(), ip(1))
        .await
        .unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn reset_answers_as_usual_when_the_mail_service_is_down(db: PgPool) {
    let (svc, mailer, _) = ada(&db).await;
    let token = forgot(&svc, &mailer).await;
    mailer.set_down(true);
    svc.reset_password(&token, NEW_PASSWORD.into(), ip(1))
        .await
        .unwrap();
    svc.login(login_input("ada@solaris.test", NEW_PASSWORD))
        .await
        .unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn forgot_racing_deletion_never_fails_internally(db: PgPool) {
    // Review: forgot locked the older reset link before the user row (token → user), deletion
    // the other way round (user → cascade to tokens): deadlock, 500.
    let (svc, mailer, id) = ada(&db).await;
    forgot(&svc, &mailer).await; // an unused older link that forgot will replace
    let actor = identity::testing::log_in(&svc, "ada@solaris.test", PASSWORD).await;
    // Park the deletion after its user lock: something holds her session rows.
    let mut holder = db.begin().await.unwrap();
    sqlx::query("SELECT 1 FROM identity.sessions WHERE user_id = $1 FOR UPDATE")
        .bind(id.0)
        .execute(&mut *holder)
        .await
        .unwrap();
    let delete = tokio::spawn({
        let svc = svc.clone();
        async move {
            svc.delete_account(
                &actor,
                identity::DeleteAccountInput {
                    password: Some(PASSWORD.to_owned()),
                    google_id_token: None,
                },
            )
            .await
        }
    });
    wait_for_lock_waiters(&db, 1).await;
    let forgot = tokio::spawn({
        let svc = svc.clone();
        async move { svc.forgot_password("ada@solaris.test", ip(2)).await }
    });
    wait_for_lock_waiters(&db, 2).await;
    holder.commit().await.unwrap();

    let deleted = delete.await.unwrap();
    let forgot = forgot.await.unwrap();
    assert!(deleted.is_ok(), "{deleted:?}");
    assert!(forgot.is_ok(), "{forgot:?}");
    assert_eq!(user_count(&db).await, 0);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_login_racing_a_reset_leaves_no_old_password_session(db: PgPool) {
    // Review: a login that verified the old password just before a reset committed created a
    // session the reset never saw, so it survived the reset (SEC-64).
    let (svc, mailer, _) = ada(&db).await;
    let token = forgot(&svc, &mailer).await;
    let parked = park_session_inserts(&db).await;
    let login = tokio::spawn({
        let svc = svc.clone();
        async move { svc.login(login_input("ada@solaris.test", PASSWORD)).await }
    });
    wait_for_lock_waiters(&db, 1).await;
    let reset = tokio::spawn({
        let svc = svc.clone();
        async move { svc.reset_password(&token, NEW_PASSWORD.into(), ip(1)).await }
    });
    finished_or_waiting(&db, &reset, 2).await;
    parked.commit().await.unwrap();

    let reset = reset.await.unwrap();
    assert!(reset.is_ok(), "{reset:?}");
    if let Ok(tokens) = login.await.unwrap() {
        assert!(
            matches!(
                kernel::ActorResolver::resolve(&svc, &tokens.access_token).await,
                Err(AppError::Unauthorized)
            ),
            "a session made with the old password survived the reset"
        );
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_handoff_redeem_racing_a_reset_leaves_no_session(db: PgPool) {
    // The same race through the hand-off code: its issuing session is revoked by the reset.
    let (svc, mailer, _) = ada(&db).await;
    let app = identity::testing::log_in_mobile(&svc, "ada@solaris.test", PASSWORD).await;
    let code = svc.issue_web_handoff(&app).await.unwrap();
    let token = forgot(&svc, &mailer).await;
    let parked = park_session_inserts(&db).await;
    let redeem = tokio::spawn({
        let svc = svc.clone();
        async move { svc.redeem_web_handoff(&code.code, None, ip(1)).await }
    });
    wait_for_lock_waiters(&db, 1).await;
    let reset = tokio::spawn({
        let svc = svc.clone();
        async move { svc.reset_password(&token, NEW_PASSWORD.into(), ip(1)).await }
    });
    finished_or_waiting(&db, &reset, 2).await;
    parked.commit().await.unwrap();

    let reset = reset.await.unwrap();
    assert!(reset.is_ok(), "{reset:?}");
    if let Ok(tokens) = redeem.await.unwrap() {
        assert!(
            matches!(
                kernel::ActorResolver::resolve(&svc, &tokens.access_token).await,
                Err(AppError::Unauthorized)
            ),
            "a hand-off session survived the reset"
        );
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_suspended_user_can_reset_but_not_log_in(db: PgPool) {
    let (svc, mailer, id) = ada(&db).await;
    identity::testing::suspend(&db, id).await;
    let token = forgot(&svc, &mailer).await;
    svc.reset_password(&token, NEW_PASSWORD.into(), ip(1))
        .await
        .unwrap();
    assert!(matches!(
        svc.login(login_input("ada@solaris.test", NEW_PASSWORD))
            .await,
        Err(AppError::AccountSuspended)
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn forgot_and_resend_have_separate_budgets(db: PgPool) {
    // "Attempt" notices and resends must not use up the reset mails of an address (spec §22).
    let (svc, mailer, _) = ada(&db).await;
    for n in 0..3u8 {
        // Each spends the shared resend budget (verified address: E-02 notices); the
        // verification mail of `ada`'s own registration spent the first of its three.
        let mut input = input("ada@solaris.test", &format!("other_{n}"));
        input.ip = ip(30 + n);
        svc.register(input).await.unwrap();
    }
    assert_eq!(
        mailer
            .sent()
            .iter()
            .filter(|m| m.template == "attempt")
            .count(),
        2
    );
    svc.forgot_password("ada@solaris.test", ip(40))
        .await
        .unwrap();
    assert_eq!(reset_mails(&mailer).len(), 1);
}

// --- checking a link before the form (BG-ID-03, W-AUTH-08, UI-060; SEC-ID-28) ---------------

#[sqlx::test(migrations = "../../db/migrations")]
async fn check_accepts_a_fresh_link_and_does_not_use_it(db: PgPool) {
    let (svc, mailer, _) = ada(&db).await;
    let token = forgot(&svc, &mailer).await;

    svc.check_reset_link(&token, ip(1)).await.unwrap();
    svc.check_reset_link(&token, ip(1)).await.unwrap();
    svc.reset_password(&token, NEW_PASSWORD.into(), ip(1))
        .await
        .unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn check_refuses_used_expired_and_superseded_links(db: PgPool) {
    let (svc, mailer) = test_service(db.clone());
    let clock = FixedClock::default();
    let svc = svc.with_clock(Arc::new(clock.clone()));
    register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;

    // Unknown.
    assert_validation(svc.check_reset_link("nope", ip(1)).await);

    // Superseded by a newer link.
    let old = forgot(&svc, &mailer).await;
    let new = forgot(&svc, &mailer).await;
    assert_validation(svc.check_reset_link(&old, ip(1)).await);
    svc.check_reset_link(&new, ip(1)).await.unwrap();

    // Used.
    svc.reset_password(&new, NEW_PASSWORD.into(), ip(1))
        .await
        .unwrap();
    assert_validation(svc.check_reset_link(&new, ip(1)).await);

    // Expired; the check does not extend it either.
    let token = forgot(&svc, &mailer).await;
    clock.advance(30 * 60 - 1);
    svc.check_reset_link(&token, ip(1)).await.unwrap();
    clock.advance(2);
    assert_validation(svc.check_reset_link(&token, ip(1)).await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn check_shares_the_reset_rate_limit(db: PgPool) {
    let (svc, mailer, _) = ada(&db).await;
    let token = forgot(&svc, &mailer).await;
    for _ in 0..30 {
        assert_validation(svc.check_reset_link("nope", ip(9)).await);
    }
    let result = svc.reset_password(&token, NEW_PASSWORD.into(), ip(9)).await;
    assert!(
        matches!(result, Err(AppError::RateLimited { .. })),
        "{result:?}"
    );
    // The budget is per address.
    svc.check_reset_link(&token, ip(10)).await.unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_password_change_racing_a_reset_does_not_undo_it(db: PgPool) {
    // SR-31 (#284): a change that verified the old password just before a reset committed must
    // not overwrite the reset's password (SEC-64). The change runs on a pool of one connection;
    // a parker takes that connection after the change read the user, so the reset commits in the
    // window between the change's check and its write.
    let (svc, mailer, _) = ada(&db).await;
    let actor = identity::testing::log_in(&svc, "ada@solaris.test", PASSWORD).await;
    let token = forgot(&svc, &mailer).await;
    let single = sqlx::postgres::PgPoolOptions::new()
        .max_connections(1)
        .connect_with((*db.connect_options()).clone())
        .await
        .unwrap();
    let changer = service_with_mailer(single.clone(), mailer.clone());

    let held = single.acquire().await.unwrap();
    let change = tokio::spawn({
        let changer = changer.clone();
        async move {
            changer
                .change_password(&actor, PASSWORD.into(), "attacker owns this one now".into())
                .await
        }
    });
    // The change now waits for the only connection; the parker queues behind it.
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    let (parked_tx, parked_rx) = tokio::sync::oneshot::channel();
    let (release_tx, release_rx) = tokio::sync::oneshot::channel::<()>();
    let parker = tokio::spawn({
        let single = single.clone();
        async move {
            let conn = single.acquire().await.unwrap();
            parked_tx.send(()).unwrap();
            release_rx.await.unwrap();
            drop(conn);
        }
    });
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    drop(held);
    // The change read the user and gave the connection back; the parker holds it now.
    parked_rx.await.unwrap();
    assert!(!change.is_finished());
    svc.reset_password(&token, NEW_PASSWORD.into(), ip(1))
        .await
        .unwrap();
    release_tx.send(()).unwrap();
    parker.await.unwrap();

    let change = change.await.unwrap();
    assert!(
        matches!(change, Err(AppError::Unauthorized)),
        "the change overwrote the reset: {change:?}"
    );
    svc.login(login_input("ada@solaris.test", NEW_PASSWORD))
        .await
        .expect("the reset's password still works");
    assert!(matches!(
        svc.login(login_input(
            "ada@solaris.test",
            "attacker owns this one now"
        ))
        .await,
        Err(AppError::Unauthorized)
    ));
}
