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
/// While Google's key server cannot be reached, keys fetched at most this long ago still check
/// tokens (Google publishes a key well before it signs with it and keeps it for days after).
const STALE_KEYS: Duration = Duration::hours(24);
/// Longest wait for Google's key server.
const FETCH_TIMEOUT: StdDuration = StdDuration::from_secs(5);

/// Who Google says signed in: the stable account id (`sub`) and the verified e-mail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoogleIdentity {
    pub subject: String,
    pub email: String,
    /// `iat`: when Google issued the token (fresh re-authentication, spec §6.1).
    pub issued_at: OffsetDateTime,
    /// Google vouches that this account owns the address now: a gmail.com address, or a
    /// Workspace account (`hd`) of the address's domain. Otherwise `email_verified` only says the
    /// address was checked once, when the Google account was made (auto-link needs this, §27).
    pub email_authoritative: bool,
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
    /// The last fetch that worked.
    fetched_at: OffsetDateTime,
    /// The last fetch, failed or not: Google is asked at most every [`MIN_REFETCH`].
    attempted_at: OffsetDateTime,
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
    /// The Workspace domain of the account, if it is one.
    hd: Option<String>,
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

        let skew = LEEWAY.whole_seconds();
        if claims.exp + skew <= now.unix_timestamp() || claims.iat > now.unix_timestamp() + skew {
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
            email_authoritative: email_authoritative(&email, claims.hd.as_deref()),
            email,
            issued_at,
        })
    }

    /// The key `kid` from the cache, fetching when the cache expired, or once (at most every
    /// [`MIN_REFETCH`]) when the kid is unknown.
    async fn key(&self, kid: &str, now: OffsetDateTime) -> Result<Option<DecodingKey>, AppError> {
        let mut cache = self.cache.lock().await;
        if let Some(cached) = cache.as_ref() {
            let fresh = cached.expires_at > now;
            let usable = fresh || now - cached.fetched_at < STALE_KEYS;
            let may_fetch = now - cached.attempted_at >= MIN_REFETCH;
            match (usable, cached.keys.get(kid)) {
                (true, Some(key)) if fresh || !may_fetch => return Ok(Some(key.clone())),
                (true, None) if !may_fetch => return Ok(None),
                (false, _) if !may_fetch => {
                    return Err(AppError::internal("Google's keys are out of date"));
                }
                _ => {}
            }
        }
        let set = match self.keys.fetch().await {
            Ok(set) => set,
            Err(error) => {
                let Some(cached) = cache.as_mut() else {
                    return Err(error);
                };
                cached.attempted_at = now;
                if cached.expires_at > now || now - cached.fetched_at < STALE_KEYS {
                    tracing::warn!("Google's keys could not be fetched; using the cached ones");
                    return Ok(cached.keys.get(kid).cloned());
                }
                return Err(error);
            }
        };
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
            attempted_at: now,
            expires_at: now + max_age,
        });
        Ok(found)
    }
}

/// Whether Google is authoritative for `email` (its documented rule): gmail.com, or the
/// account's Workspace domain `hd`.
fn email_authoritative(email: &str, hd: Option<&str>) -> bool {
    let Some((_, domain)) = email.rsplit_once('@') else {
        return false;
    };
    domain.eq_ignore_ascii_case("gmail.com")
        || hd.is_some_and(|hd| !hd.is_empty() && domain.eq_ignore_ascii_case(hd))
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
