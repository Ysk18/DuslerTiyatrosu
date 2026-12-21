//! `POST /api/auth/google` as a use case (identity auth spec §8.3): every branch of the sequence,
//! suspension, the disabled state, limits and races.

mod common;

use std::net::IpAddr;

use common::{PASSWORD, register, suspend, user_count, user_id, wait_for_lock_waiters};
use identity::{
    GoogleSignInInput,
    testing::{
        GoogleTestKeys, google_sign_in, google_test_service, google_token, register_and_verify,
        test_service,
    },
};
use kernel::{ActorResolver, AppError};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

const SUB: &str = "110169484474386276334";

async fn sessions_of(db: &PgPool, user: Uuid) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM identity.sessions WHERE user_id = $1")
        .bind(user)
        .fetch_one(db)
        .await
        .unwrap()
}

async fn links(db: &PgPool) -> Vec<(String, String, Uuid, String)> {
    sqlx::query_as(
        "SELECT provider, subject, user_id, email::text FROM identity.oauth_identities
          ORDER BY created_at",
    )
    .fetch_all(db)
    .await
    .unwrap()
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_new_google_user_gets_a_verified_account_without_password(db: PgPool) {
    let (svc, _, keys) = google_test_service(db.clone());
    assert!(svc.google_enabled());
    let signed_in = google_sign_in(&svc, &keys, SUB, "Ece.Yilmaz@gmail.com")
        .await
        .unwrap();
    assert!(signed_in.created);
    let me = &signed_in.tokens.user;
    assert_eq!(me.email, "Ece.Yilmaz@gmail.com");
    assert_eq!(me.username, "ece_yilmaz");
    assert!(!me.has_password);
    assert!(me.google_linked);
    assert_eq!(me.google_email.as_deref(), Some("Ece.Yilmaz@gmail.com"));
    assert_eq!(me.country, "TR");

    let (verified, hash): (bool, Option<String>) = sqlx::query_as(
        "SELECT email_verified_at IS NOT NULL, password_hash FROM identity.users WHERE id = $1",
    )
    .bind(me.id)
    .fetch_one(&db)
    .await
    .unwrap();
    assert!(verified, "Google accounts are verified by Google (D4)");
    assert!(hash.is_none());
    assert_eq!(
        links(&db).await,
        vec![(
            "google".to_owned(),
            SUB.to_owned(),
            me.id,
            "Ece.Yilmaz@gmail.com".to_owned()
        )]
    );
    // The tokens are real.
    let actor = svc.resolve(&signed_in.tokens.access_token).await.unwrap();
    assert_eq!(actor.id.0, me.id);
    svc.refresh(&signed_in.tokens.refresh_token, IpAddr::from([10, 0, 0, 3]))
        .await
        .unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn known_subject_logs_into_the_same_account(db: PgPool) {
    let (svc, _, keys) = google_test_service(db.clone());
    let first = google_sign_in(&svc, &keys, SUB, "ece@gmail.com")
        .await
        .unwrap();
    // The Google account's address changed: still the same Solaris account, whose e-mail stays.
    let second = google_sign_in(&svc, &keys, SUB, "ece.new@gmail.com")
        .await
        .unwrap();
    assert!(!second.created);
    assert_eq!(second.tokens.user.id, first.tokens.user.id);
    assert_eq!(second.tokens.user.email, "ece@gmail.com");
    assert_eq!(
        second.tokens.user.google_email.as_deref(),
        Some("ece.new@gmail.com")
    );
    assert_eq!(user_count(&db).await, 1);
    assert_eq!(sessions_of(&db, first.tokens.user.id).await, 2);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn google_email_of_a_verified_account_links_to_it(db: PgPool) {
    let (svc, mailer, keys) = google_test_service(db.clone());
    // A gmail.com address: Google vouches for it (see the tests below for the others).
    let ada = register_and_verify(&svc, &mailer, "ada@gmail.com", "ada", PASSWORD).await;
    let signed_in = google_sign_in(&svc, &keys, SUB, "ADA@gmail.com")
        .await
        .unwrap();
    assert!(!signed_in.created);
    assert_eq!(signed_in.tokens.user.id, ada.0);
    assert_eq!(signed_in.tokens.user.username, "ada");
    assert!(signed_in.tokens.user.has_password);
    assert!(signed_in.tokens.user.google_linked);
    assert_eq!(user_count(&db).await, 1);
    assert_eq!(links(&db).await.len(), 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_pending_account_is_replaced_by_a_verified_google_account(db: PgPool) {
    // Google vouches for a gmail.com address (SR-33: only then may it create the account).
    let (svc, _, keys) = google_test_service(db.clone());
    register(&svc, "ada@gmail.com", "ada").await;
    let pending = user_id(&db, "ada@gmail.com").await;

    let signed_in = google_sign_in(&svc, &keys, SUB, "ada@gmail.com")
        .await
        .unwrap();
    // A Google sign-in never takes over an unverified account's data: it is deleted, and a new
    // verified account takes its e-mail (and its username, which counts as free).
    assert!(signed_in.created);
    assert_ne!(signed_in.tokens.user.id, pending);
    assert_eq!(signed_in.tokens.user.username, "ada");
    assert!(!signed_in.tokens.user.has_password);
    assert_eq!(user_count(&db).await, 1);
    assert!(common::is_verified(&db, "ada@gmail.com").await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn generated_username_skips_taken_and_reserved_names(db: PgPool) {
    let (svc, mailer, keys) = google_test_service(db.clone());
    register_and_verify(&svc, &mailer, "ece@solaris.test", "ece", PASSWORD).await;
    register_and_verify(&svc, &mailer, "ece2@solaris.test", "ece2", PASSWORD).await;
    // A pending account holds a name too, until the clean-up removes it.
    register(&svc, "ece3@solaris.test", "ece3").await;

    let ece = google_sign_in(&svc, &keys, "1", "ece@gmail.com")
        .await
        .unwrap();
    assert_eq!(ece.tokens.user.username, "ece4");
    let admin = google_sign_in(&svc, &keys, "2", "Admin@gmail.com")
        .await
        .unwrap();
    assert_eq!(admin.tokens.user.username, "admin2");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn suspended_user_gets_account_suspended_and_no_session(db: PgPool) {
    let (svc, mailer, keys) = google_test_service(db.clone());
    let first = google_sign_in(&svc, &keys, SUB, "ece@gmail.com")
        .await
        .unwrap();
    let ece = first.tokens.user.id;
    suspend(&db, ece).await;
    let result = google_sign_in(&svc, &keys, SUB, "ece@gmail.com").await;
    assert!(matches!(result, Err(AppError::AccountSuspended)));
    assert_eq!(sessions_of(&db, ece).await, 1);

    // A suspended account is not linked by its e-mail either.
    let ada = register_and_verify(&svc, &mailer, "ada@gmail.com", "ada", PASSWORD).await;
    suspend(&db, ada.0).await;
    let result = google_sign_in(&svc, &keys, "other-sub", "ada@gmail.com").await;
    assert!(matches!(result, Err(AppError::AccountSuspended)));
    assert_eq!(links(&db).await.len(), 1);
    assert_eq!(sessions_of(&db, ada.0).await, 0);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn invalid_token_is_unauthorized_and_creates_nothing(db: PgPool) {
    let (svc, _, keys) = google_test_service(db.clone());
    let mut claims = GoogleTestKeys::claims(SUB, "ece@gmail.com", time::OffsetDateTime::now_utc());
    claims["aud"] = json!("someone-elses-app.apps.googleusercontent.com");
    for id_token in [keys.sign(&claims), "not-a-token".to_owned()] {
        let result = svc
            .google_sign_in(GoogleSignInInput {
                id_token,
                user_agent: None,
                ip: common::ip(1),
            })
            .await;
        assert!(matches!(result, Err(AppError::Unauthorized)), "{result:?}");
    }
    assert_eq!(user_count(&db).await, 0);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn google_disabled_is_not_found(db: PgPool) {
    // `GOOGLE_CLIENT_IDS` unset (the test configuration has none).
    let (svc, _) = test_service(db.clone());
    assert!(!svc.google_enabled());
    let keys = GoogleTestKeys::new();
    let result = svc
        .google_sign_in(GoogleSignInInput {
            id_token: google_token(&keys, SUB, "ece@gmail.com"),
            user_agent: None,
            ip: common::ip(1),
        })
        .await;
    assert!(matches!(result, Err(AppError::NotFound)), "{result:?}");
    assert_eq!(user_count(&db).await, 0);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn sign_in_is_rate_limited_per_ip(db: PgPool) {
    let (svc, _, _) = google_test_service(db);
    let attempt = |last| {
        svc.google_sign_in(GoogleSignInInput {
            id_token: "not-a-token".to_owned(),
            user_agent: None,
            ip: common::ip(last),
        })
    };
    // 30 per minute per IP (spec §12: refresh and google; passkey login is not built, ADR 0032).
    for _ in 0..30 {
        assert!(matches!(attempt(7).await, Err(AppError::Unauthorized)));
    }
    assert!(matches!(
        attempt(7).await,
        Err(AppError::RateLimited { .. })
    ));
    assert!(matches!(attempt(8).await, Err(AppError::Unauthorized)));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn concurrent_first_sign_ins_make_one_account(db: PgPool) {
    let (svc, _, keys) = google_test_service(db.clone());
    let (a, b) = tokio::join!(
        google_sign_in(&svc, &keys, SUB, "ece@gmail.com"),
        google_sign_in(&svc, &keys, SUB, "ece@gmail.com"),
    );
    let (a, b) = (a.unwrap(), b.unwrap());
    assert_eq!(a.tokens.user.id, b.tokens.user.id);
    assert!(
        a.created ^ b.created,
        "exactly one of them created the account"
    );
    assert_eq!(user_count(&db).await, 1);
    assert_eq!(links(&db).await.len(), 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn auto_link_refuses_an_account_linked_to_another_google_account(db: PgPool) {
    let (svc, mailer, keys) = google_test_service(db.clone());
    let ada = register_and_verify(&svc, &mailer, "ada@gmail.com", "ada", PASSWORD).await;
    sqlx::query(
        "INSERT INTO identity.oauth_identities (provider, subject, user_id, email, created_at)
         VALUES ('google', 'first-google-account', $1, 'ada.personal@gmail.com', now())",
    )
    .bind(ada.0)
    .execute(&db)
    .await
    .unwrap();

    let result = google_sign_in(&svc, &keys, "second-google-account", "ada@gmail.com").await;
    assert!(matches!(result, Err(AppError::Conflict(_))), "{result:?}");
    assert_eq!(links(&db).await.len(), 1);
    assert_eq!(user_count(&db).await, 1);
    assert_eq!(sessions_of(&db, ada.0).await, 0);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_session_needs_the_link_to_still_exist(db: PgPool) {
    let (svc, _, keys) = google_test_service(db.clone());
    let first = google_sign_in(&svc, &keys, SUB, "ece@gmail.com")
        .await
        .unwrap();
    let ece = first.tokens.user.id;

    // Park the next sign-in on the user row, then remove the link (an unlink that commits while
    // the sign-in runs): the sign-in must not start a session on a link that is gone.
    let mut holder = db.begin().await.unwrap();
    sqlx::query("SELECT 1 FROM identity.users WHERE id = $1 FOR UPDATE")
        .bind(ece)
        .execute(&mut *holder)
        .await
        .unwrap();
    let task = {
        let (svc, keys) = (svc.clone(), keys.clone());
        tokio::spawn(async move { google_sign_in(&svc, &keys, SUB, "ece@gmail.com").await })
    };
    wait_for_lock_waiters(&db, 1).await;
    sqlx::query("DELETE FROM identity.oauth_identities WHERE user_id = $1")
        .bind(ece)
        .execute(&mut *holder)
        .await
        .unwrap();
    holder.commit().await.unwrap();

    let result = task.await.unwrap();
    assert!(matches!(result, Err(AppError::Unauthorized)), "{result:?}");
    assert_eq!(sessions_of(&db, ece).await, 1);
}

/// Signs in with a token whose claims the test shaped.
async fn sign_in_with(
    svc: &identity::IdentityService,
    keys: &GoogleTestKeys,
    claims: serde_json::Value,
) -> Result<identity::GoogleSignIn, AppError> {
    svc.google_sign_in(GoogleSignInInput {
        id_token: keys.sign(&claims),
        user_agent: None,
        ip: IpAddr::from([10, 0, 0, 3]),
    })
    .await
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_address_google_does_not_vouch_for_does_not_auto_link(db: PgPool) {
    // ada@solaris.test on a Google account without `hd`: Google checked the address once, when
    // that Google account was made; it may have changed hands since (an expired domain, a
    // reused work address). Such a sign-in must not open Ada's account.
    let (svc, mailer, keys) = google_test_service(db.clone());
    let ada = register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    let claims = GoogleTestKeys::claims(SUB, "ada@solaris.test", time::OffsetDateTime::now_utc());
    let result = sign_in_with(&svc, &keys, claims.clone()).await;
    assert!(matches!(result, Err(AppError::Conflict(_))), "{result:?}");
    assert!(links(&db).await.is_empty());
    assert_eq!(user_count(&db).await, 1);
    assert_eq!(sessions_of(&db, ada.0).await, 0);

    // A Workspace for another domain does not vouch for it either.
    let mut other = claims;
    other["hd"] = json!("other.test");
    let result = sign_in_with(&svc, &keys, other).await;
    assert!(matches!(result, Err(AppError::Conflict(_))), "{result:?}");
    assert!(links(&db).await.is_empty());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_workspace_address_auto_links(db: PgPool) {
    let (svc, mailer, keys) = google_test_service(db.clone());
    let ada = register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    let mut claims =
        GoogleTestKeys::claims(SUB, "ada@solaris.test", time::OffsetDateTime::now_utc());
    claims["hd"] = json!("solaris.test");
    let signed_in = sign_in_with(&svc, &keys, claims).await.unwrap();
    assert!(!signed_in.created);
    assert_eq!(signed_in.tokens.user.id, ada.0);
    assert_eq!(links(&db).await.len(), 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_address_google_does_not_vouch_for_cannot_sign_up(db: PgPool) {
    // SR-33 (#286): a Google account may no longer own an address Google does not vouch for (an
    // expired domain, a reused work address). It must not create a verified account for it,
    // which the real owner would later reset and share with it.
    let (svc, mailer, keys) = google_test_service(db.clone());
    let result = google_sign_in(&svc, &keys, SUB, "ece@outlook.test").await;
    assert!(matches!(result, Err(AppError::Conflict(_))), "{result:?}");
    assert_eq!(user_count(&db).await, 0);
    assert!(links(&db).await.is_empty());
    assert!(mailer.sent().is_empty());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_unvouched_google_sign_up_keeps_a_pending_registration(db: PgPool) {
    // SR-33 (#286): the refusal deletes nothing; the registration in flight goes on.
    let (svc, _, keys) = google_test_service(db.clone());
    register(&svc, "ada@solaris.test", "ada").await;
    let pending = user_id(&db, "ada@solaris.test").await;

    let result = google_sign_in(&svc, &keys, SUB, "ada@solaris.test").await;
    assert!(matches!(result, Err(AppError::Conflict(_))), "{result:?}");
    assert_eq!(user_id(&db, "ada@solaris.test").await, pending);
    assert!(!common::is_verified(&db, "ada@solaris.test").await);
    assert!(links(&db).await.is_empty());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_unvouched_refusal_says_nothing_about_the_account(db: PgPool) {
    // The same `409` whether a verified account, a pending one or none has the address.
    let (svc, mailer, keys) = google_test_service(db.clone());
    register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    register(&svc, "baran@solaris.test", "baran").await;
    let mut messages = Vec::new();
    for (sub, email) in [
        ("1", "ada@solaris.test"),
        ("2", "baran@solaris.test"),
        ("3", "nobody@solaris.test"),
    ] {
        match google_sign_in(&svc, &keys, sub, email).await {
            Err(AppError::Conflict(message)) => messages.push(message),
            other => panic!("{email}: {:?}", other.map(|signed_in| signed_in.created)),
        }
    }
    assert!(
        messages.windows(2).all(|pair| pair[0] == pair[1]),
        "{messages:?}"
    );
}

// --- the notice mail E-05 (ADR 0027): every link, never a new account ---

fn notices(mailer: &identity::mail::MemoryMailer) -> Vec<identity::mail::Mail> {
    mailer
        .sent()
        .into_iter()
        .filter(|mail| mail.template == "google-linked")
        .collect()
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_auto_link_sends_one_notice(db: PgPool) {
    let (svc, mailer, keys) = google_test_service(db.clone());
    register_and_verify(&svc, &mailer, "ada@gmail.com", "ada", PASSWORD).await;
    google_sign_in(&svc, &keys, SUB, "ADA@gmail.com")
        .await
        .unwrap();
    let sent = notices(&mailer);
    assert_eq!(sent.len(), 1, "{sent:?}");
    assert_eq!(sent[0].to, "ada@gmail.com");
    assert_eq!(
        sent[0].subject,
        "Google was connected to your Solaris account"
    );
    assert!(sent[0].text.contains("ADA@gmail.com"), "{}", sent[0].text);

    // The next sign-ins use the link; nothing new is linked.
    google_sign_in(&svc, &keys, SUB, "ADA@gmail.com")
        .await
        .unwrap();
    assert_eq!(notices(&mailer).len(), 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_workspace_auto_link_sends_one_notice(db: PgPool) {
    let (svc, mailer, keys) = google_test_service(db.clone());
    register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    let mut claims =
        GoogleTestKeys::claims(SUB, "ada@solaris.test", time::OffsetDateTime::now_utc());
    claims["hd"] = json!("solaris.test");
    sign_in_with(&svc, &keys, claims).await.unwrap();
    assert_eq!(notices(&mailer).len(), 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_new_google_account_sends_no_notice(db: PgPool) {
    // Creating an account with Google is not a link to an existing account.
    let (svc, mailer, keys) = google_test_service(db.clone());
    let first = google_sign_in(&svc, &keys, SUB, "ece@gmail.com")
        .await
        .unwrap();
    assert!(first.created);
    google_sign_in(&svc, &keys, SUB, "ece@gmail.com")
        .await
        .unwrap();
    assert!(mailer.sent().is_empty(), "{:?}", mailer.sent());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_pending_account_replaced_by_google_sends_no_notice(db: PgPool) {
    let (svc, mailer, keys) = google_test_service(db.clone());
    register(&svc, "ada@gmail.com", "ada").await;
    let created = google_sign_in(&svc, &keys, SUB, "ada@gmail.com")
        .await
        .unwrap();
    assert!(created.created);
    assert!(notices(&mailer).is_empty());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_refused_auto_link_sends_no_notice(db: PgPool) {
    let (svc, mailer, keys) = google_test_service(db.clone());
    register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    // Google does not vouch for this address (no `hd`): 409, nothing linked.
    let result = google_sign_in(&svc, &keys, SUB, "ada@solaris.test").await;
    assert!(matches!(result, Err(AppError::Conflict(_))), "{result:?}");
    assert!(notices(&mailer).is_empty());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_suspended_account_is_not_auto_linked_and_gets_no_notice(db: PgPool) {
    let (svc, mailer, keys) = google_test_service(db.clone());
    let ada = register_and_verify(&svc, &mailer, "ada@gmail.com", "ada", PASSWORD).await;
    suspend(&db, ada.0).await;
    let result = google_sign_in(&svc, &keys, SUB, "ada@gmail.com").await;
    assert!(
        matches!(result, Err(AppError::AccountSuspended)),
        "{result:?}"
    );
    assert!(links(&db).await.is_empty());
    assert!(notices(&mailer).is_empty());
}

#[sqlx::test(migrations = "../../db/migrations")]
#[tracing_test::traced_test]
async fn a_mail_failure_on_auto_link_keeps_the_link_and_the_session(db: PgPool) {
    let (svc, mailer, keys) = google_test_service(db.clone());
    let ada = register_and_verify(&svc, &mailer, "ada@gmail.com", "ada", PASSWORD).await;
    mailer.set_down(true);
    let token = google_token(&keys, SUB, "ada@gmail.com");
    let signed_in = svc
        .google_sign_in(GoogleSignInInput {
            id_token: token.clone(),
            user_agent: None,
            ip: IpAddr::from([10, 0, 0, 4]),
        })
        .await
        .unwrap();
    assert_eq!(signed_in.tokens.user.id, ada.0);
    assert_eq!(links(&db).await.len(), 1);
    assert_eq!(sessions_of(&db, ada.0).await, 1);
    assert!(logs_contain("mail not sent"));
    assert!(logs_contain("google-linked"));
    assert!(!logs_contain("ada@gmail.com"));
    assert!(!logs_contain(&token));
}

/// The names a first Google sign-in tries (spec §8.3, auth-google): `base`, `base2`, …,
/// `base100`, then `base` with a random number of 4 to 7 digits. They are looked up in at most
/// two queries, not one per name (review of #151): the sign-up holds a transaction, and the row
/// lock of a pending account it replaces, while it searches.
#[sqlx::test(migrations = "../../db/migrations")]
#[tracing_test::traced_test]
async fn generated_username_falls_back_to_a_random_number_in_two_lookups(db: PgPool) {
    // `ece`, `ece2`, …, `ece100` are taken.
    sqlx::query(
        "INSERT INTO identity.users (id, email, username, email_verified_at)
         SELECT gen_random_uuid(), 'ece' || n || '@solaris.test',
                CASE WHEN n = 1 THEN 'ece' ELSE 'ece' || n END, now()
           FROM generate_series(1, 100) AS n",
    )
    .execute(&db)
    .await
    .unwrap();
    let (svc, _, keys) = google_test_service(db.clone());
    let ece = google_sign_in(&svc, &keys, SUB, "ece@gmail.com")
        .await
        .unwrap();

    let name = ece.tokens.user.username;
    let number = name.strip_prefix("ece").unwrap_or_default();
    assert!(
        (4..=7).contains(&number.len()) && number.bytes().all(|b| b.is_ascii_digit()),
        "{name}"
    );
    assert!(number.parse::<u32>().unwrap() >= 1000, "{name}");
    // sqlx logs every statement (`sqlx::query`, debug), its text on one line.
    logs_assert(|lines: &[&str]| {
        let lookups = lines
            .iter()
            .filter(|line| {
                line.contains("sqlx::query")
                    && line.contains("FROM identity.users")
                    && line.contains("WHERE username")
            })
            .count();
        if lookups <= 2 {
            Ok(())
        } else {
            Err(format!("{lookups} username lookups"))
        }
    });
}
