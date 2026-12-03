//! Google ID token verification (identity auth spec D8, §8.3). The clients get an ID token from
//! Google (Google Identity Services on the web, `google_sign_in` in the app) and send it to the
//! API; the API checks it against Google's published keys. No client secret is involved.

use std::{collections::HashMap, sync::Arc, time::Duration as StdDuration};

use async_trait::async_trait;
use jsonwebtoken::{Algorithm, DecodingKey, Validation};
use kernel::AppError;
use serde::Deserialize;
use serde_json::Value;
use time::{Duration, OffsetDateTime};
use tokio::sync::Mutex;

/// Where Google publishes the keys that sign its ID tokens.
pub const GOOGLE_JWKS_URL: &str = "https://www.googleapis.com/oauth2/v3/certs";
/// The two spellings Google uses for `iss`.
const ISSUERS: [&str; 2] = ["accounts.google.com", "https://accounts.google.com"];
/// Clock skew allowed on `exp`.
const LEEWAY: Duration = Duration::seconds(60);
/// How long keys stay cached when Google sends no `max-age`.
const DEFAULT_MAX_AGE: Duration = Duration::minutes(5);
/// An unknown `kid` refetches the keys at most this often, so made-up kids cannot make the API
/// flood Google.
const MIN_REFETCH: Duration = Duration::seconds(60);
/// Longest wait for Google's key server.
const FETCH_TIMEOUT: StdDuration = StdDuration::from_secs(5);

/// Who Google says signed in: the stable account id (`sub`) and the verified e-mail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoogleIdentity {
    pub subject: String,
    pub email: String,
    /// `iat`: when Google issued the token (fresh re-authentication, spec §6.1).
    pub issued_at: OffsetDateTime,
}

/// One RSA public key of Google's JWKS (`n` and `e` base64url, as published).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoogleKey {
    pub kid: String,
    pub n: String,
    pub e: String,
}

/// The published keys and how long they may be cached (`Cache-Control: max-age`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoogleKeySet {
    pub keys: Vec<GoogleKey>,
    pub max_age: Option<StdDuration>,
}

/// Where the keys come from: Google over HTTPS ([`HttpGoogleKeys`]) or, in tests,
/// `testing::GoogleTestKeys`.
#[async_trait]
pub trait GoogleKeys: Send + Sync {
    async fn fetch(&self) -> Result<GoogleKeySet, AppError>;
}

/// Google's JWKS over HTTPS.
pub struct HttpGoogleKeys {
    client: reqwest::Client,
    url: String,
}

impl HttpGoogleKeys {
    pub fn new(url: impl Into<String>) -> Self {
        let client = reqwest::Client::builder()
            .timeout(FETCH_TIMEOUT)
            .build()
            .expect("an HTTP client with a timeout");
        Self {
            client,
            url: url.into(),
        }
    }

    /// The real key server, [`GOOGLE_JWKS_URL`].
    pub fn google() -> Self {
        Self::new(GOOGLE_JWKS_URL)
    }
}

#[derive(Deserialize)]
struct Jwks {
    keys: Vec<Jwk>,
}

#[derive(Deserialize)]
struct Jwk {
    kty: String,
    kid: Option<String>,
    n: Option<String>,
    e: Option<String>,
}

#[async_trait]
impl GoogleKeys for HttpGoogleKeys {
    async fn fetch(&self) -> Result<GoogleKeySet, AppError> {
        let response = self
            .client
            .get(&self.url)
            .send()
            .await
            .and_then(reqwest::Response::error_for_status)
            .map_err(|error| AppError::internal(format!("Google keys unavailable: {error}")))?;
        let max_age = response
            .headers()
            .get(reqwest::header::CACHE_CONTROL)
            .and_then(|value| value.to_str().ok())
            .and_then(max_age);
        let jwks: Jwks = response
            .json()
            .await
            .map_err(|error| AppError::internal(format!("Google keys unreadable: {error}")))?;
        let keys = jwks
            .keys
            .into_iter()
            .filter(|key| key.kty == "RSA")
            .filter_map(|key| {
                Some(GoogleKey {
                    kid: key.kid?,
                    n: key.n?,
                    e: key.e?,
                })
            })
            .collect();
        Ok(GoogleKeySet { keys, max_age })
    }
}

/// `max-age=<seconds>` of a `Cache-Control` value.
fn max_age(cache_control: &str) -> Option<StdDuration> {
    cache_control.split(',').find_map(|directive| {
        let (name, value) = directive.trim().split_once('=')?;
        name.trim()
            .eq_ignore_ascii_case("max-age")
            .then(|| value.trim().parse().ok().map(StdDuration::from_secs))
            .flatten()
    })
}

struct CachedKeys {
    keys: HashMap<String, DecodingKey>,
    fetched_at: OffsetDateTime,
    expires_at: OffsetDateTime,
}

/// Checks Google ID tokens: RS256 with a published key, `iss`, `aud` ∈ the configured client ids,
/// `exp` (one minute of skew), `email_verified`. Keys are cached until their `max-age`.
pub struct GoogleVerifier {
    client_ids: Vec<String>,
    keys: Arc<dyn GoogleKeys>,
    /// Held across a fetch, so concurrent requests wait for one fetch instead of each asking.
    cache: Mutex<Option<CachedKeys>>,
}

#[derive(Deserialize)]
struct Claims {
    sub: String,
    email: Option<String>,
    email_verified: Option<Value>,
    iat: i64,
    exp: i64,
}

impl GoogleVerifier {
    pub fn new(client_ids: Vec<String>, keys: Arc<dyn GoogleKeys>) -> Self {
        Self {
            client_ids,
            keys,
            cache: Mutex::new(None),
        }
    }

    /// The identity in `token` at time `now`. Every invalid token is `Unauthorized` (the reason
    /// is not logged with the token); keys that cannot be fetched are `Internal`.
    pub async fn verify(
        &self,
        token: &str,
        now: OffsetDateTime,
    ) -> Result<GoogleIdentity, AppError> {
        let header = jsonwebtoken::decode_header(token).map_err(|_| AppError::Unauthorized)?;
        if header.alg != Algorithm::RS256 {
            return Err(AppError::Unauthorized);
        }
        let kid = header.kid.ok_or(AppError::Unauthorized)?;
        let key = self.key(&kid, now).await?.ok_or(AppError::Unauthorized)?;

        let mut validation = Validation::new(Algorithm::RS256);
        // `exp` is checked below against the service's clock, not the system time.
        validation.validate_exp = false;
        validation.required_spec_claims = ["iss", "aud", "sub"].map(str::to_owned).into();
        validation.set_issuer(&ISSUERS);
        validation.set_audience(&self.client_ids);
        let claims = jsonwebtoken::decode::<Claims>(token, &key, &validation)
            .map_err(|_| AppError::Unauthorized)?
            .claims;

        if claims.exp + LEEWAY.whole_seconds() <= now.unix_timestamp() {
            return Err(AppError::Unauthorized);
        }
        let verified = match claims.email_verified {
            Some(Value::Bool(verified)) => verified,
            Some(Value::String(text)) => text == "true",
            _ => false,
        };
        let email = claims
            .email
            .filter(|email| !email.trim().is_empty())
            .ok_or(AppError::Unauthorized)?;
        if !verified || claims.sub.is_empty() {
            return Err(AppError::Unauthorized);
        }
        let issued_at =
            OffsetDateTime::from_unix_timestamp(claims.iat).map_err(|_| AppError::Unauthorized)?;
        Ok(GoogleIdentity {
            subject: claims.sub,
            email,
            issued_at,
        })
    }

    /// The key `kid` from the cache, fetching when the cache expired, or once (at most every
    /// [`MIN_REFETCH`]) when the kid is unknown.
    async fn key(&self, kid: &str, now: OffsetDateTime) -> Result<Option<DecodingKey>, AppError> {
        let mut cache = self.cache.lock().await;
        if let Some(cached) = cache.as_ref().filter(|cached| cached.expires_at > now) {
            if let Some(key) = cached.keys.get(kid) {
                return Ok(Some(key.clone()));
            }
            if now - cached.fetched_at < MIN_REFETCH {
                return Ok(None);
            }
        }
        let set = self.keys.fetch().await?;
        let keys = set
            .keys
            .iter()
            .filter_map(|key| {
                DecodingKey::from_rsa_components(&key.n, &key.e)
                    .ok()
                    .map(|decoding| (key.kid.clone(), decoding))
            })
            .collect::<HashMap<_, _>>();
        let max_age = set
            .max_age
            .and_then(|age| Duration::try_from(age).ok())
            .unwrap_or(DEFAULT_MAX_AGE);
        let found = keys.get(kid).cloned();
        *cache = Some(CachedKeys {
            keys,
            fetched_at: now,
            expires_at: now + max_age,
        });
        Ok(found)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn max_age_is_read_from_cache_control() {
        assert_eq!(
            max_age("public, max-age=19415, must-revalidate, no-transform"),
            Some(StdDuration::from_secs(19415))
        );
        assert_eq!(max_age("Max-Age = 60"), Some(StdDuration::from_secs(60)));
        assert_eq!(max_age("MAX-AGE=60"), Some(StdDuration::from_secs(60)));
        assert_eq!(max_age("no-store"), None);
        assert_eq!(max_age("max-age=soon"), None);
    }
}
