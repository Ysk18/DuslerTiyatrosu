//! Google ID tokens for tests: an RSA key made in the test signs them, and [`GoogleTestKeys`]
//! serves its public half as the JWKS, so no test ever calls Google.

use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use async_trait::async_trait;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use kernel::AppError;
use rsa::{RsaPrivateKey, pkcs1::EncodeRsaPrivateKey, traits::PublicKeyParts};
use serde_json::{Value, json};
use time::OffsetDateTime;

use crate::google::{GoogleKey, GoogleKeySet, GoogleKeys};

/// The client id of every test service with Google enabled (`aud` of [`GoogleTestKeys::claims`]).
pub const TEST_GOOGLE_CLIENT_ID: &str = "test-web.apps.googleusercontent.com";

/// Three keys, made once per test binary (RSA key generation is slow without optimisation).
fn rsa_keys() -> &'static [RsaPrivateKey; 3] {
    static KEYS: OnceLock<[RsaPrivateKey; 3]> = OnceLock::new();
    KEYS.get_or_init(|| {
        let mut rng = rsa::rand_core::OsRng;
        std::array::from_fn(|_| RsaPrivateKey::new(&mut rng, 2048).expect("test RSA key"))
    })
}

struct State {
    /// Published keys: `(kid, index into rsa_keys())`.
    published: Vec<(String, usize)>,
    /// The key new tokens are signed with.
    current: usize,
    max_age: Option<Duration>,
    fetches: usize,
    /// Fetches fail (Google unreachable).
    failing: bool,
}

/// A fake Google key server and token issuer. Clones share their state.
#[derive(Clone)]
pub struct GoogleTestKeys(Arc<Mutex<State>>);

impl Default for GoogleTestKeys {
    fn default() -> Self {
        Self::new()
    }
}

impl GoogleTestKeys {
    /// Publishes one key (`kid` `test-key-0`), cached for an hour.
    pub fn new() -> Self {
        Self(Arc::new(Mutex::new(State {
            published: vec![("test-key-0".to_owned(), 0)],
            current: 0,
            max_age: Some(Duration::from_secs(3600)),
            fetches: 0,
            failing: false,
        })))
    }

    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        self.0.lock().expect("google test keys")
    }

    /// Google's key rotation: publishes a second key and signs new tokens with it.
    pub fn rotate(&self) {
        let mut state = self.state();
        state.published.push(("test-key-1".to_owned(), 1));
        state.current = 1;
    }

    /// The `Cache-Control: max-age` the next fetches report (`None`: no header).
    pub fn set_max_age(&self, max_age: Option<Duration>) {
        self.state().max_age = max_age;
    }

    /// Makes the next fetches fail (`true`), as when Google cannot be reached, or work again.
    pub fn set_failing(&self, failing: bool) {
        self.state().failing = failing;
    }

    /// How often the keys were fetched (failed fetches included).
    pub fn fetches(&self) -> usize {
        self.state().fetches
    }

    /// Claims Google puts in an ID token for the test client: `iss`, `aud`, `sub`, `email`,
    /// `email_verified: true`, `iat` = `now`, `exp` = `now` + 1 hour. Change fields with
    /// `claims["aud"] = json!(…)` before signing.
    pub fn claims(subject: &str, email: &str, now: OffsetDateTime) -> Value {
        let iat = now.unix_timestamp();
        json!({
            "iss": "https://accounts.google.com",
            "aud": TEST_GOOGLE_CLIENT_ID,
            "azp": TEST_GOOGLE_CLIENT_ID,
            "sub": subject,
            "email": email,
            "email_verified": true,
            "name": "Test User",
            "iat": iat,
            "exp": iat + 3600,
        })
    }

    /// An RS256 token signed with the current key, as Google issues it.
    pub fn sign(&self, claims: &Value) -> String {
        let (kid, index) = {
            let state = self.state();
            let current = state.current;
            let kid = state
                .published
                .iter()
                .find(|(_, index)| *index == current)
                .map(|(kid, _)| kid.clone())
                .expect("current key is published");
            (kid, current)
        };
        sign_with(index, &kid, claims)
    }

    /// A token whose header names the published key but whose signature comes from another key.
    pub fn sign_with_a_foreign_key(&self, claims: &Value) -> String {
        let kid = self.state().published[0].0.clone();
        sign_with(2, &kid, claims)
    }

    /// The same claims under `alg: HS256`, keyed with the public modulus (algorithm confusion).
    pub fn sign_hs256(&self, claims: &Value) -> String {
        let kid = self.state().published[0].0.clone();
        let mut header = Header::new(Algorithm::HS256);
        header.kid = Some(kid);
        let secret = rsa_keys()[0].n().to_bytes_be();
        jsonwebtoken::encode(&header, claims, &EncodingKey::from_secret(&secret))
            .expect("sign test token")
    }

    /// The published keys in Google's JWKS format (`{"keys": [...]}`).
    pub fn jwks_json(&self) -> Value {
        let keys: Vec<Value> = self
            .state()
            .published
            .iter()
            .map(|(kid, index)| {
                let key = public_parts(*index, kid);
                json!({"kty": "RSA", "alg": "RS256", "use": "sig", "kid": key.kid, "n": key.n, "e": key.e})
            })
            .collect();
        json!({ "keys": keys })
    }
}

fn public_parts(index: usize, kid: &str) -> GoogleKey {
    let key = &rsa_keys()[index];
    GoogleKey {
        kid: kid.to_owned(),
        n: URL_SAFE_NO_PAD.encode(key.n().to_bytes_be()),
        e: URL_SAFE_NO_PAD.encode(key.e().to_bytes_be()),
    }
}

fn sign_with(index: usize, kid: &str, claims: &Value) -> String {
    let der = rsa_keys()[index].to_pkcs1_der().expect("PKCS#1 DER");
    let mut header = Header::new(Algorithm::RS256);
    header.kid = Some(kid.to_owned());
    jsonwebtoken::encode(&header, claims, &EncodingKey::from_rsa_der(der.as_bytes()))
        .expect("sign test token")
}

#[async_trait]
impl GoogleKeys for GoogleTestKeys {
    async fn fetch(&self) -> Result<GoogleKeySet, AppError> {
        let mut state = self.state();
        state.fetches += 1;
        if state.failing {
            return Err(AppError::internal("Google's keys are unreachable (test)"));
        }
        Ok(GoogleKeySet {
            keys: state
                .published
                .iter()
                .map(|(kid, index)| public_parts(*index, kid))
                .collect(),
            max_age: state.max_age,
        })
    }
}
