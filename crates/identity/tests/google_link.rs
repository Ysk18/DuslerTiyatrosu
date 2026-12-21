//! Linking and unlinking Google from the account settings (identity auth spec §9.2,
//! `POST`/`DELETE /api/auth/google/link`; W-ACCOUNT-01, M-ACCOUNT-01). A link needs no
//! password; every new link sends the notice mail E-05 (ADR 0027, SEC-ID-21).

mod common;

use std::sync::Arc;

use common::{PASSWORD, ip, user_count};
use identity::{
    IdentityService,
    mail::{Mail, MemoryMailer},
    testing::{
        GoogleTestKeys, google_sign_in, google_test_service, google_token, log_in, log_in_mobile,
        register_and_verify, subscribe, test_service,
    },
};
use kernel::{Actor, ActorResolver, AppError, DomainEvent};
use sqlx::PgPool;

async fn ada(db: &PgPool) -> (IdentityService, Arc<MemoryMailer>, GoogleTestKeys, Actor) {
    let (svc, mailer, keys) = google_test_service(db.clone());
    register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    let actor = log_in(&svc, "ada@solaris.test", PASSWORD).await;
    (svc, mailer, keys, actor)
}

async fn links(db: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM identity.oauth_identities")
        .fetch_one(db)
        .await
        .unwrap()
}

/// The "Google was connected" notices (E-05) sent so far.
fn notices(mailer: &MemoryMailer) -> Vec<Mail> {
    mailer
        .sent()
        .into_iter()
        .filter(|mail| mail.template == "google-linked")
        .collect()
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn link_adds_google_to_my_account(db: PgPool) {
    let (svc, _, keys, actor) = ada(&db).await;
    // Any Google account may be linked, also one with another address.
    svc.link_google(
        &actor,
        &google_token(&keys, "google-ada", "ada.films@gmail.test"),
    )
    .await
    .unwrap();
    let me = svc.me(&actor).await.unwrap();
    assert!(me.google_linked);
    assert_eq!(me.google_email.as_deref(), Some("ada.films@gmail.test"));
    assert_eq!(me.email, "ada@solaris.test");

    // That Google account now logs into this account.
    let signed_in = google_sign_in(&svc, &keys, "google-ada", "ada.films@gmail.test")
        .await
        .unwrap();
    assert!(!signed_in.created);
    assert_eq!(signed_in.tokens.user.id, actor.id.0);
    assert_eq!(user_count(&db).await, 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn link_sends_one_notice_naming_the_google_address(db: PgPool) {
    let (svc, mailer, keys, actor) = ada(&db).await;
    svc.link_google(
        &actor,
        &google_token(&keys, "google-ada", "ada.films@gmail.test"),
    )
    .await
    .unwrap();
    let sent = notices(&mailer);
    assert_eq!(sent.len(), 1, "{sent:?}");
    let notice = &sent[0];
    // To the account's address, not the Google one: the owner must hear of it.
    assert_eq!(notice.to, "ada@solaris.test");
    assert_eq!(
        notice.subject,
        "Google was connected to your Solaris account"
    );
    assert!(
        notice.text.contains("ada.films@gmail.test"),
        "{}",
        notice.text
    );
    assert!(notice.text.contains("Hi ada,"));
    assert!(
        notice.text.contains("/settings/account"),
        "the way to disconnect: {}",
        notice.text
    );
    // Logging into that Google account later is not a new link.
    google_sign_in(&svc, &keys, "google-ada", "ada.films@gmail.test")
        .await
        .unwrap();
    assert_eq!(notices(&mailer).len(), 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn linking_the_same_google_account_again_is_ok_and_sends_no_second_notice(db: PgPool) {
    let (svc, mailer, keys, actor) = ada(&db).await;
    for _ in 0..2 {
        svc.link_google(&actor, &google_token(&keys, "google-ada", "ada@gmail.test"))
            .await
            .unwrap();
    }
    assert_eq!(links(&db).await, 1);
    assert_eq!(notices(&mailer).len(), 1, "nothing new was linked");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn linking_a_google_account_of_someone_else_is_conflict_and_sends_nothing(db: PgPool) {
    let (svc, mailer, keys, actor) = ada(&db).await;
    google_sign_in(&svc, &keys, "google-ece", "ece@gmail.com")
        .await
        .unwrap();
    let before = mailer.sent().len();
    let result = svc
        .link_google(&actor, &google_token(&keys, "google-ece", "ece@gmail.test"))
        .await;
    assert!(matches!(result, Err(AppError::Conflict(_))), "{result:?}");
    assert!(!svc.me(&actor).await.unwrap().google_linked);
    assert_eq!(links(&db).await, 1);
    assert_eq!(mailer.sent().len(), before, "a refused link sends nothing");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn linking_a_second_google_account_is_conflict_and_sends_nothing_more(db: PgPool) {
    let (svc, mailer, keys, actor) = ada(&db).await;
    svc.link_google(&actor, &google_token(&keys, "first", "ada@gmail.test"))
        .await
        .unwrap();
    let result = svc
        .link_google(&actor, &google_token(&keys, "second", "ada2@gmail.test"))
        .await;
    assert!(matches!(result, Err(AppError::Conflict(_))), "{result:?}");
    assert_eq!(
        svc.me(&actor).await.unwrap().google_email.as_deref(),
        Some("ada@gmail.test")
    );
    let sent = notices(&mailer);
    assert_eq!(sent.len(), 1, "only the first link: {sent:?}");
    assert!(!sent[0].text.contains("ada2@gmail.test"));
}

#[sqlx::test(migrations = "../../db/migrations")]
#[tracing_test::traced_test]
async fn a_mail_failure_does_not_undo_the_link_and_logs_no_address(db: PgPool) {
    let (svc, mailer, keys, actor) = ada(&db).await;
    mailer.set_down(true);
    let token = google_token(&keys, "google-ada", "ada.films@gmail.test");
    svc.link_google(&actor, &token).await.unwrap();
    assert_eq!(links(&db).await, 1);
    assert!(svc.me(&actor).await.unwrap().google_linked);
    assert!(logs_contain("mail not sent"));
    assert!(logs_contain("google-linked"));
    assert!(!logs_contain("ada@solaris.test"));
    assert!(!logs_contain("ada.films@gmail.test"));
    assert!(!logs_contain(&token));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_invalid_google_token_is_validation_not_unauthorized(db: PgPool) {
    // `401` on a Bearer route means "your session ended" to both clients (they refresh, then
    // log out); a bad Google token is a failed confirmation instead.
    let (svc, mailer, keys, actor) = ada(&db).await;
    let mut claims = GoogleTestKeys::claims(
        "google-ada",
        "ada@gmail.test",
        time::OffsetDateTime::now_utc(),
    );
    claims["aud"] = serde_json::json!("another-app.apps.googleusercontent.com");
    for token in [keys.sign(&claims), "not-a-token".to_owned()] {
        let result = svc.link_google(&actor, &token).await;
        assert!(matches!(result, Err(AppError::Validation(_))), "{result:?}");
    }
    assert_eq!(links(&db).await, 0);
    assert!(notices(&mailer).is_empty());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn linking_without_google_configured_is_not_found(db: PgPool) {
    let (svc, mailer) = test_service(db.clone());
    register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    let actor = log_in(&svc, "ada@solaris.test", PASSWORD).await;
    let keys = GoogleTestKeys::new();
    let result = svc
        .link_google(&actor, &google_token(&keys, "google-ada", "ada@gmail.test"))
        .await;
    assert!(matches!(result, Err(AppError::NotFound)), "{result:?}");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn unlink_removes_the_link(db: PgPool) {
    let (svc, _, keys, actor) = ada(&db).await;
    svc.link_google(
        &actor,
        &google_token(&keys, "google-ada", "ada.films@gmail.test"),
    )
    .await
    .unwrap();
    svc.unlink_google(&actor).await.unwrap();
    let me = svc.me(&actor).await.unwrap();
    assert!(!me.google_linked);
    assert_eq!(me.google_email, None);
    assert_eq!(links(&db).await, 0);
    // Nothing linked: still Ok.
    svc.unlink_google(&actor).await.unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn linking_again_after_an_unlink_sends_a_new_notice(db: PgPool) {
    let (svc, mailer, keys, actor) = ada(&db).await;
    let token = || google_token(&keys, "google-ada", "ada@gmail.test");
    svc.link_google(&actor, &token()).await.unwrap();
    svc.unlink_google(&actor).await.unwrap();
    svc.link_google(&actor, &token()).await.unwrap();
    assert_eq!(notices(&mailer).len(), 2);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn unlink_without_password_is_conflict(db: PgPool) {
    let (svc, _, keys) = google_test_service(db.clone());
    let signed_in = google_sign_in(&svc, &keys, "google-ece", "ece@gmail.com")
        .await
        .unwrap();
    let actor = svc.resolve(&signed_in.tokens.access_token).await.unwrap();
    // The user could no longer log in at all (design: "Set a password first").
    let result = svc.unlink_google(&actor).await;
    assert!(matches!(result, Err(AppError::Conflict(_))), "{result:?}");
    assert_eq!(links(&db).await, 1);
}

// SR-01 (#254, ADR 0038): the owner's way back from a link they did not make. Mallory holds a
// session of Ada's account and links her own Google account.

async fn mallory_links(svc: &IdentityService, keys: &GoogleTestKeys) -> Actor {
    let mallory = log_in(svc, "ada@solaris.test", PASSWORD).await;
    svc.link_google(&mallory, &mallory_token(keys))
        .await
        .unwrap();
    mallory
}

fn mallory_token(keys: &GoogleTestKeys) -> String {
    google_token(keys, "google-mallory", "mallory@gmail.test")
}

fn assert_ended(result: Result<(), AppError>) {
    assert!(matches!(result, Err(AppError::Unauthorized)), "{result:?}");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn unlink_ends_every_other_session_and_keeps_this_one(db: PgPool) {
    let (svc, _, keys, ada) = ada(&db).await;
    let mallory = mallory_links(&svc, &keys).await;
    let mut events = subscribe(&svc);

    svc.unlink_google(&ada).await.unwrap();

    assert_eq!(links(&db).await, 0);
    svc.ensure_session_active(&ada).await.unwrap();
    assert_ended(svc.ensure_session_active(&mallory).await);
    // Published once, after commit, so Mallory's sockets close.
    match events.try_recv().unwrap() {
        DomainEvent::SessionsRevoked { user, sessions } => {
            assert_eq!(user, ada.id);
            assert_eq!(sessions, vec![mallory.session]);
        }
        other => panic!("unexpected {other:?}"),
    }
    assert!(events.try_recv().is_err());
    // Her Google account no longer opens the account (and cannot make one: not vouched).
    let result = google_sign_in(&svc, &keys, "google-mallory", "mallory@gmail.test").await;
    assert!(matches!(result, Err(AppError::Conflict(_))), "{result:?}");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn unlink_with_nothing_linked_ends_no_session(db: PgPool) {
    let (svc, _, _, ada) = ada(&db).await;
    let other = log_in(&svc, "ada@solaris.test", PASSWORD).await;
    let mut events = subscribe(&svc);
    svc.unlink_google(&ada).await.unwrap();
    svc.ensure_session_active(&other).await.unwrap();
    assert!(events.try_recv().is_err());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn unlink_in_a_handoff_browser_keeps_it_and_its_app_session(db: PgPool) {
    // A browser session a hand-off code made lives as long as its app session (ADR 0036):
    // revoking the app's would log out the browser that pressed Disconnect.
    let (svc, mailer, keys) = google_test_service(db.clone());
    register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    let app = log_in_mobile(&svc, "ada@solaris.test", PASSWORD).await;
    let code = svc.issue_web_handoff(&app).await.unwrap();
    let web = svc
        .redeem_web_handoff(&code.code, Some("browser"), ip(1))
        .await
        .unwrap();
    let browser = svc.resolve(&web.access_token).await.unwrap();
    let mallory = mallory_links(&svc, &keys).await;

    svc.unlink_google(&browser).await.unwrap();

    svc.ensure_session_active(&browser).await.unwrap();
    svc.ensure_session_active(&app).await.unwrap();
    assert_ended(svc.ensure_session_active(&mallory).await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn link_attempts_never_use_up_the_owners_unlink(db: PgPool) {
    let (svc, _, keys, ada) = ada(&db).await;
    let mallory = mallory_links(&svc, &keys).await;
    // The same Google account again and junk tokens, until her session is refused.
    for _ in 0..4 {
        svc.link_google(&mallory, &mallory_token(&keys))
            .await
            .unwrap();
    }
    for _ in 0..5 {
        let result = svc.link_google(&mallory, "not-a-token").await;
        assert!(matches!(result, Err(AppError::Validation(_))), "{result:?}");
    }
    let result = svc.link_google(&mallory, &mallory_token(&keys)).await;
    assert!(
        matches!(result, Err(AppError::RateLimited { .. })),
        "{result:?}"
    );

    svc.unlink_google(&ada).await.unwrap();
    assert_eq!(links(&db).await, 0);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn junk_link_attempts_of_one_session_leave_the_others_alone(db: PgPool) {
    let (svc, _, keys, ada) = ada(&db).await;
    let mallory = log_in(&svc, "ada@solaris.test", PASSWORD).await;
    for _ in 0..10 {
        let result = svc.link_google(&mallory, "not-a-token").await;
        assert!(matches!(result, Err(AppError::Validation(_))), "{result:?}");
    }
    let result = svc.link_google(&mallory, "not-a-token").await;
    assert!(
        matches!(result, Err(AppError::RateLimited { .. })),
        "{result:?}"
    );
    svc.link_google(&ada, &google_token(&keys, "google-ada", "ada@gmail.test"))
        .await
        .unwrap();
    assert_eq!(links(&db).await, 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn only_new_links_count_towards_the_accounts_hourly_links(db: PgPool) {
    // Ten new links an hour per account bound the notices E-05; linking the same Google account
    // again links nothing and counts nothing there.
    let (svc, mailer, keys, ada) = ada(&db).await;
    let token = |n: u32| google_token(&keys, &format!("google-ada-{n}"), "ada@gmail.test");
    for _ in 0..10 {
        svc.link_google(&ada, &token(0)).await.unwrap();
    }
    let second = log_in(&svc, "ada@solaris.test", PASSWORD).await;
    for n in 1..10 {
        svc.unlink_google(&second).await.unwrap();
        svc.link_google(&second, &token(n)).await.unwrap();
    }
    assert_eq!(notices(&mailer).len(), 10);

    let third = log_in(&svc, "ada@solaris.test", PASSWORD).await;
    svc.unlink_google(&third).await.unwrap();
    let result = svc.link_google(&third, &token(10)).await;
    assert!(
        matches!(result, Err(AppError::RateLimited { .. })),
        "{result:?}"
    );
    assert_eq!(links(&db).await, 0);
    assert_eq!(notices(&mailer).len(), 10);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_session_ended_meanwhile_can_neither_link_nor_unlink(db: PgPool) {
    // Mallory's request was resolved before Ada ended her session: under the user row lock the
    // session is checked again, so she cannot link again after Ada's Disconnect.
    let (svc, _, keys, ada) = ada(&db).await;
    let mallory = log_in(&svc, "ada@solaris.test", PASSWORD).await;
    svc.logout_all(&ada).await.unwrap();

    assert_ended(svc.link_google(&mallory, &mallory_token(&keys)).await);
    assert_eq!(links(&db).await, 0);

    let ada = log_in(&svc, "ada@solaris.test", PASSWORD).await;
    svc.link_google(&ada, &google_token(&keys, "google-ada", "ada@gmail.test"))
        .await
        .unwrap();
    assert_ended(svc.unlink_google(&mallory).await);
    assert_eq!(links(&db).await, 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_account_made_with_google_cannot_link_another_and_gets_no_notice(db: PgPool) {
    // Every account without a password already has its Google account (it was made with it).
    let (svc, mailer, keys) = google_test_service(db.clone());
    let signed_in = google_sign_in(&svc, &keys, "google-ece", "ece@gmail.com")
        .await
        .unwrap();
    let actor = svc.resolve(&signed_in.tokens.access_token).await.unwrap();
    let result = svc
        .link_google(
            &actor,
            &google_token(&keys, "google-other", "ece2@gmail.test"),
        )
        .await;
    assert!(matches!(result, Err(AppError::Conflict(_))), "{result:?}");
    assert_eq!(links(&db).await, 1);
    // Creating an account with Google is not a link.
    assert!(notices(&mailer).is_empty(), "{:?}", mailer.sent());
}
