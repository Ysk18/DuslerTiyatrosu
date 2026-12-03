//! Linking and unlinking Google from the account settings (identity auth spec §9.2,
//! `POST`/`DELETE /api/auth/google/link`; W-ACCOUNT-01, M-ACCOUNT-01). A link needs no
//! password; every new link sends the notice mail E-05 (ADR 0027, SEC-ID-21).

mod common;

use std::sync::Arc;

use common::{PASSWORD, user_count};
use identity::{
    IdentityService,
    mail::{Mail, MemoryMailer},
    testing::{
        GoogleTestKeys, google_sign_in, google_test_service, google_token, log_in,
        register_and_verify, test_service,
    },
};
use kernel::{Actor, ActorResolver, AppError};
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
async fn linking_needs_no_password(db: PgPool) {
    // ADR 0027: the session is enough; the notice mail tells the owner instead.
    let (svc, mailer, keys, actor) = ada(&db).await;
    svc.link_google(&actor, &google_token(&keys, "google-ada", "ada@gmail.test"))
        .await
        .unwrap();
    assert_eq!(links(&db).await, 1);
    assert_eq!(notices(&mailer).len(), 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn linking_a_google_account_of_someone_else_is_conflict_and_sends_nothing(db: PgPool) {
    let (svc, mailer, keys, actor) = ada(&db).await;
    google_sign_in(&svc, &keys, "google-ece", "ece@gmail.test")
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
    let signed_in = google_sign_in(&svc, &keys, "google-ece", "ece@gmail.test")
        .await
        .unwrap();
    let actor = svc.resolve(&signed_in.tokens.access_token).await.unwrap();
    // The user could no longer log in at all (design: "Set a password first").
    let result = svc.unlink_google(&actor).await;
    assert!(matches!(result, Err(AppError::Conflict(_))), "{result:?}");
    assert_eq!(links(&db).await, 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn link_and_unlink_are_rate_limited_per_user(db: PgPool) {
    let (svc, _, _, actor) = ada(&db).await;
    // 10 per hour per user, link and unlink together.
    for _ in 0..5 {
        assert!(matches!(
            svc.link_google(&actor, "not-a-token").await,
            Err(AppError::Validation(_))
        ));
        svc.unlink_google(&actor).await.unwrap();
    }
    assert!(matches!(
        svc.unlink_google(&actor).await,
        Err(AppError::RateLimited { .. })
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_account_made_with_google_cannot_link_another_and_gets_no_notice(db: PgPool) {
    // Every account without a password already has its Google account (it was made with it).
    let (svc, mailer, keys) = google_test_service(db.clone());
    let signed_in = google_sign_in(&svc, &keys, "google-ece", "ece@gmail.test")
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
