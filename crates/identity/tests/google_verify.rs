//! Google ID token verification (identity auth spec D8, §8.3). Tokens are signed with a key made
//! in the test; the keys come from `GoogleTestKeys` or a local HTTP server, never from Google.

use std::sync::Arc;
use std::time::Duration;

use identity::{
    GoogleKeys, GoogleVerifier, HttpGoogleKeys,
    testing::{GoogleTestKeys, TEST_GOOGLE_CLIENT_ID},
};
use kernel::AppError;
use serde_json::json;
use time::OffsetDateTime;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{method, path},
};

const SUB: &str = "110169484474386276334";
const EMAIL: &str = "ece@gmail.test";

fn now() -> OffsetDateTime {
    OffsetDateTime::from_unix_timestamp(1_796_000_000).unwrap()
}

fn verifier(keys: &GoogleTestKeys) -> GoogleVerifier {
    GoogleVerifier::new(
        vec![
            "ios.apps.googleusercontent.com".to_owned(),
            TEST_GOOGLE_CLIENT_ID.to_owned(),
        ],
        Arc::new(keys.clone()),
    )
}

async fn refused(verifier: &GoogleVerifier, token: &str, at: OffsetDateTime) {
    let result = verifier.verify(token, at).await;
    assert!(
        matches!(result, Err(AppError::Unauthorized)),
        "{:?}",
        result.map(|identity| identity.subject)
    );
}

#[tokio::test]
async fn a_valid_token_gives_subject_and_email() {
    let keys = GoogleTestKeys::new();
    let token = keys.sign(&GoogleTestKeys::claims(SUB, EMAIL, now()));
    let identity = verifier(&keys).verify(&token, now()).await.unwrap();
    assert_eq!(identity.subject, SUB);
    assert_eq!(identity.email, EMAIL);
    assert_eq!(identity.issued_at, now());
}

#[tokio::test]
async fn both_issuer_spellings_are_accepted() {
    let keys = GoogleTestKeys::new();
    let mut claims = GoogleTestKeys::claims(SUB, EMAIL, now());
    claims["iss"] = json!("accounts.google.com");
    verifier(&keys)
        .verify(&keys.sign(&claims), now())
        .await
        .unwrap();
}

#[tokio::test]
async fn wrong_issuer_is_refused() {
    let keys = GoogleTestKeys::new();
    let mut claims = GoogleTestKeys::claims(SUB, EMAIL, now());
    claims["iss"] = json!("https://evil.example");
    refused(&verifier(&keys), &keys.sign(&claims), now()).await;
}

#[tokio::test]
async fn wrong_audience_is_refused() {
    let keys = GoogleTestKeys::new();
    let mut claims = GoogleTestKeys::claims(SUB, EMAIL, now());
    claims["aud"] = json!("another-app.apps.googleusercontent.com");
    refused(&verifier(&keys), &keys.sign(&claims), now()).await;
}

#[tokio::test]
async fn expired_token_is_refused() {
    let keys = GoogleTestKeys::new();
    let token = keys.sign(&GoogleTestKeys::claims(SUB, EMAIL, now()));
    let verifier = verifier(&keys);
    // Valid for an hour, plus one minute of clock skew.
    verifier
        .verify(&token, now() + time::Duration::seconds(3600 + 59))
        .await
        .unwrap();
    refused(
        &verifier,
        &token,
        now() + time::Duration::seconds(3600 + 61),
    )
    .await;
}

#[tokio::test]
async fn unverified_google_email_is_refused() {
    let keys = GoogleTestKeys::new();
    let verifier = verifier(&keys);
    for value in [json!(false), json!("false"), json!(null)] {
        let mut claims = GoogleTestKeys::claims(SUB, EMAIL, now());
        claims["email_verified"] = value;
        refused(&verifier, &keys.sign(&claims), now()).await;
    }
    // Older tokens carried the flag as a string.
    let mut claims = GoogleTestKeys::claims(SUB, EMAIL, now());
    claims["email_verified"] = json!("true");
    verifier.verify(&keys.sign(&claims), now()).await.unwrap();
}

#[tokio::test]
async fn a_token_without_subject_or_email_is_refused() {
    let keys = GoogleTestKeys::new();
    let verifier = verifier(&keys);
    for field in ["sub", "email", "iat"] {
        let mut claims = GoogleTestKeys::claims(SUB, EMAIL, now());
        claims.as_object_mut().unwrap().remove(field);
        refused(&verifier, &keys.sign(&claims), now()).await;
    }
    let mut claims = GoogleTestKeys::claims(SUB, EMAIL, now());
    claims["email"] = json!("");
    refused(&verifier, &keys.sign(&claims), now()).await;
}

#[tokio::test]
async fn bad_signature_is_refused() {
    let keys = GoogleTestKeys::new();
    let claims = GoogleTestKeys::claims(SUB, EMAIL, now());
    let verifier = verifier(&keys);
    refused(&verifier, &keys.sign_with_a_foreign_key(&claims), now()).await;
    // A token changed after signing.
    let token = keys.sign(&claims);
    let mut parts: Vec<String> = token.split('.').map(str::to_owned).collect();
    let mut other = GoogleTestKeys::claims("someone-else", EMAIL, now()).to_string();
    other = base64_url(&other);
    parts[1] = other;
    refused(&verifier, &parts.join("."), now()).await;
    refused(&verifier, "not a token", now()).await;
}

#[tokio::test]
async fn other_algorithms_are_refused() {
    let keys = GoogleTestKeys::new();
    let claims = GoogleTestKeys::claims(SUB, EMAIL, now());
    refused(&verifier(&keys), &keys.sign_hs256(&claims), now()).await;
}

#[tokio::test]
async fn keys_are_cached_until_max_age() {
    let keys = GoogleTestKeys::new();
    keys.set_max_age(Some(Duration::from_secs(600)));
    let verifier = verifier(&keys);
    let token = keys.sign(&GoogleTestKeys::claims(SUB, EMAIL, now()));
    verifier.verify(&token, now()).await.unwrap();
    verifier
        .verify(&token, now() + time::Duration::seconds(599))
        .await
        .unwrap();
    assert_eq!(keys.fetches(), 1);
    verifier
        .verify(&token, now() + time::Duration::seconds(601))
        .await
        .unwrap();
    assert_eq!(keys.fetches(), 2);
}

#[tokio::test]
async fn without_max_age_keys_are_cached_five_minutes() {
    let keys = GoogleTestKeys::new();
    keys.set_max_age(None);
    let verifier = verifier(&keys);
    let token = keys.sign(&GoogleTestKeys::claims(SUB, EMAIL, now()));
    verifier.verify(&token, now()).await.unwrap();
    verifier
        .verify(&token, now() + time::Duration::seconds(299))
        .await
        .unwrap();
    assert_eq!(keys.fetches(), 1);
    verifier
        .verify(&token, now() + time::Duration::seconds(301))
        .await
        .unwrap();
    assert_eq!(keys.fetches(), 2);
}

#[tokio::test]
async fn unknown_kid_refetches_once() {
    let keys = GoogleTestKeys::new();
    let verifier = verifier(&keys);
    let first = keys.sign(&GoogleTestKeys::claims(SUB, EMAIL, now()));
    verifier.verify(&first, now()).await.unwrap();
    assert_eq!(keys.fetches(), 1);

    // Google starts signing with a new key while ours are still cached.
    keys.rotate();
    let later = now() + time::Duration::seconds(120);
    let rotated = keys.sign(&GoogleTestKeys::claims(SUB, EMAIL, later));
    verifier.verify(&rotated, later).await.unwrap();
    assert_eq!(keys.fetches(), 2);
    // Both keys are known now: no more fetches.
    verifier.verify(&first, later).await.unwrap();
    verifier.verify(&rotated, later).await.unwrap();
    assert_eq!(keys.fetches(), 2);
}

#[tokio::test]
async fn unknown_kid_right_after_a_fetch_does_not_refetch() {
    let keys = GoogleTestKeys::new();
    let verifier = verifier(&keys);
    let first = keys.sign(&GoogleTestKeys::claims(SUB, EMAIL, now()));
    verifier.verify(&first, now()).await.unwrap();
    keys.rotate();
    let soon = now() + time::Duration::seconds(30);
    let rotated = keys.sign(&GoogleTestKeys::claims(SUB, EMAIL, soon));
    // Within a minute of the last fetch an unknown kid is refused without asking Google again,
    // so made-up kids cannot make the API flood Google.
    refused(&verifier, &rotated, soon).await;
    assert_eq!(keys.fetches(), 1);
}

#[tokio::test]
async fn http_keys_read_the_jwks_and_max_age() {
    let keys = GoogleTestKeys::new();
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/oauth2/v3/certs"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header(
                    "cache-control",
                    "public, max-age=19415, must-revalidate, no-transform",
                )
                .set_body_json(keys.jwks_json()),
        )
        .expect(1)
        .mount(&server)
        .await;
    let http = HttpGoogleKeys::new(format!("{}/oauth2/v3/certs", server.uri()));
    let set = http.fetch().await.unwrap();
    assert_eq!(set.max_age, Some(Duration::from_secs(19415)));
    assert_eq!(set.keys.len(), 1);
    assert_eq!(set.keys[0].kid, "test-key-0");

    // A verifier over HTTP keys verifies tokens and fetches once for two tokens.
    server.verify().await;
    server.reset().await;
    let verifier = GoogleVerifier::new(vec![TEST_GOOGLE_CLIENT_ID.to_owned()], Arc::new(http));
    let token = keys.sign(&GoogleTestKeys::claims(SUB, EMAIL, now()));
    Mock::given(method("GET"))
        .and(path("/oauth2/v3/certs"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("cache-control", "public, max-age=600")
                .set_body_json(keys.jwks_json()),
        )
        .expect(1)
        .mount(&server)
        .await;
    verifier.verify(&token, now()).await.unwrap();
    verifier.verify(&token, now()).await.unwrap();
}

#[tokio::test]
async fn unreachable_keys_are_an_internal_error_not_a_bad_token() {
    let keys = GoogleTestKeys::new();
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(503))
        .mount(&server)
        .await;
    let verifier = GoogleVerifier::new(
        vec![TEST_GOOGLE_CLIENT_ID.to_owned()],
        Arc::new(HttpGoogleKeys::new(server.uri())),
    );
    let token = keys.sign(&GoogleTestKeys::claims(SUB, EMAIL, now()));
    let result = verifier.verify(&token, now()).await;
    assert!(matches!(result, Err(AppError::Internal(_))));
}

fn base64_url(text: &str) -> String {
    use base64::Engine;
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(text)
}

#[tokio::test]
async fn a_token_issued_in_the_future_is_refused() {
    let keys = GoogleTestKeys::new();
    let verifier = verifier(&keys);
    // Within the minute of clock skew it passes; later it would stretch the deletion's
    // "issued in the last 10 minutes" (spec §6.1, §8.3).
    let skewed = keys.sign(&GoogleTestKeys::claims(
        SUB,
        EMAIL,
        now() + time::Duration::seconds(30),
    ));
    verifier.verify(&skewed, now()).await.unwrap();
    let future = keys.sign(&GoogleTestKeys::claims(
        SUB,
        EMAIL,
        now() + time::Duration::seconds(120),
    ));
    refused(&verifier, &future, now()).await;
}

#[tokio::test]
async fn google_vouches_for_gmail_and_workspace_addresses_only() {
    // Google is authoritative for an address only on gmail.com or with `hd` (a Workspace
    // domain); elsewhere `email_verified` was true once, when the account was made.
    let keys = GoogleTestKeys::new();
    let verifier = verifier(&keys);
    let vouches = |email: &str, hd: Option<&str>| {
        let mut claims = GoogleTestKeys::claims(SUB, email, now());
        if let Some(hd) = hd {
            claims["hd"] = json!(hd);
        }
        keys.sign(&claims)
    };
    for (email, hd, expected) in [
        ("ece@gmail.com", None, true),
        ("Ece@GMail.com", None, true),
        ("ece@solaris.test", Some("solaris.test"), true),
        ("ece@Solaris.Test", Some("solaris.test"), true),
        ("ece@solaris.test", None, false),
        ("ece@gmail.com.evil.test", None, false),
        ("ece@solaris.test", Some("other.test"), false),
        ("ece@outlook.com", None, false),
    ] {
        let identity = verifier.verify(&vouches(email, hd), now()).await.unwrap();
        assert_eq!(identity.email_authoritative, expected, "{email} {hd:?}");
    }
}

#[tokio::test]
async fn cached_keys_still_work_while_google_is_unreachable() {
    let keys = GoogleTestKeys::new();
    keys.set_max_age(Some(Duration::from_secs(600)));
    let verifier = verifier(&keys);
    verifier
        .verify(
            &keys.sign(&GoogleTestKeys::claims(SUB, EMAIL, now())),
            now(),
        )
        .await
        .unwrap();
    keys.set_failing(true);

    // The cache expired and the refetch fails: the old keys still check tokens.
    let later = now() + time::Duration::hours(2);
    let token = keys.sign(&GoogleTestKeys::claims(SUB, EMAIL, later));
    verifier.verify(&token, later).await.unwrap();
    assert_eq!(keys.fetches(), 2);
    // And Google is asked again at most once a minute meanwhile.
    verifier
        .verify(&token, later + time::Duration::seconds(30))
        .await
        .unwrap();
    assert_eq!(keys.fetches(), 2);
    verifier
        .verify(&token, later + time::Duration::seconds(61))
        .await
        .unwrap();
    assert_eq!(keys.fetches(), 3);

    // A day after the last good fetch the old keys are no longer trusted.
    let much_later = now() + time::Duration::hours(25);
    let token = keys.sign(&GoogleTestKeys::claims(SUB, EMAIL, much_later));
    let result = verifier.verify(&token, much_later).await;
    assert!(matches!(result, Err(AppError::Internal(_))));
}

#[tokio::test]
async fn a_failing_fetch_does_not_let_unknown_kids_hammer_google() {
    let keys = GoogleTestKeys::new();
    let verifier = verifier(&keys);
    verifier
        .verify(
            &keys.sign(&GoogleTestKeys::claims(SUB, EMAIL, now())),
            now(),
        )
        .await
        .unwrap();
    keys.rotate();
    keys.set_failing(true);
    let soon = now() + time::Duration::seconds(90);
    let rotated = keys.sign(&GoogleTestKeys::claims(SUB, EMAIL, soon));
    // The unknown kid asks Google once; the failure counts as an attempt.
    assert!(verifier.verify(&rotated, soon).await.is_err());
    for seconds in [1, 10, 30] {
        let at = soon + time::Duration::seconds(seconds);
        refused(&verifier, &rotated, at).await;
    }
    assert_eq!(keys.fetches(), 2);
}
