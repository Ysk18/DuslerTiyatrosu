//! Access tokens (JWT, HS256) and opaque random tokens (identity auth spec §7).

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation};
use kernel::{AppError, SessionId, UserId};
use rand::{TryRng, rngs::SysRng};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::config::SecretBytes;

/// Lifetime of an access token: 15 minutes (`expires_in` of `TokenResponse`).
pub const ACCESS_TOKEN_SECS: i64 = 900;
/// Clock skew accepted when checking `exp`.
const LEEWAY_SECS: i64 = 30;
const ISSUER: &str = "solaris";
const AUDIENCE: &str = "solaris";

/// JWT claims. No role: resolution reads it fresh (spec §7.1).
#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct Claims {
    pub(crate) sub: Uuid,
    pub(crate) sid: Uuid,
    pub(crate) iat: i64,
    pub(crate) exp: i64,
    pub(crate) iss: String,
    pub(crate) aud: String,
}

pub(crate) fn issue_access_token(
    secret: &SecretBytes,
    user: UserId,
    session: SessionId,
    now: OffsetDateTime,
) -> String {
    let iat = now.unix_timestamp();
    let claims = Claims {
        sub: user.0,
        sid: session.0,
        iat,
        exp: iat + ACCESS_TOKEN_SECS,
        iss: ISSUER.to_owned(),
        aud: AUDIENCE.to_owned(),
    };
    jsonwebtoken::encode(
        &Header::new(Algorithm::HS256),
        &claims,
        &EncodingKey::from_secret(secret.expose()),
    )
    .expect("HS256 signing cannot fail")
}

/// Checks signature (HS256 only), `iss`, `aud` and `exp` against `now` (30 s leeway). Any
/// failure is `Unauthorized`, without saying why.
pub(crate) fn verify_access_token(
    secret: &SecretBytes,
    token: &str,
    now: OffsetDateTime,
) -> Result<(UserId, SessionId), AppError> {
    let mut validation = Validation::new(Algorithm::HS256);
    validation.set_issuer(&[ISSUER]);
    validation.set_audience(&[AUDIENCE]);
    validation.set_required_spec_claims(&["exp", "iss", "aud", "sub"]);
    // `exp` is checked below against the injected clock, not the system time.
    validation.validate_exp = false;
    let data = jsonwebtoken::decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.expose()),
        &validation,
    )
    .map_err(|_| AppError::Unauthorized)?;
    let claims = data.claims;
    if claims.exp + LEEWAY_SECS < now.unix_timestamp() {
        return Err(AppError::Unauthorized);
    }
    Ok((UserId(claims.sub), SessionId(claims.sid)))
}

/// A random token for refresh, e-mail links, WebSocket tickets and hand-off codes: 32 bytes from
/// the OS RNG, sent as base64url (43 characters); only `hash` is stored.
pub(crate) struct OpaqueToken {
    pub(crate) plain: String,
    pub(crate) hash: [u8; 32],
}

pub(crate) fn new_opaque_token() -> OpaqueToken {
    let mut bytes = [0u8; 32];
    SysRng
        .try_fill_bytes(&mut bytes)
        .expect("the OS random number generator is available");
    let plain = URL_SAFE_NO_PAD.encode(bytes);
    let hash = hash_opaque(&plain);
    OpaqueToken { plain, hash }
}

/// SHA-256 of the token as sent to the client (high-entropy tokens need no slow hash).
pub(crate) fn hash_opaque(plain: &str) -> [u8; 32] {
    Sha256::digest(plain.as_bytes()).into()
}

#[cfg(test)]
mod tests {
    use time::macros::datetime;
    use uuid::Uuid;

    use super::*;
    use crate::config::SecretBytes;

    fn secret(byte: u8) -> SecretBytes {
        SecretBytes::new(vec![byte; 32]).unwrap()
    }

    const NOW: OffsetDateTime = datetime!(2026-11-19 12:00 UTC);

    fn ids() -> (UserId, SessionId) {
        (UserId(Uuid::now_v7()), SessionId(Uuid::now_v7()))
    }

    #[test]
    fn access_token_round_trips() {
        let (user, session) = ids();
        let token = issue_access_token(&secret(1), user, session, NOW);
        assert_eq!(
            verify_access_token(&secret(1), &token, NOW).unwrap(),
            (user, session)
        );
        let later = NOW + time::Duration::seconds(899);
        assert!(verify_access_token(&secret(1), &token, later).is_ok());
    }

    #[test]
    fn expired_access_token_is_rejected() {
        let (user, session) = ids();
        let token = issue_access_token(&secret(1), user, session, NOW);
        // 900 s lifetime + 30 s leeway.
        assert!(
            verify_access_token(&secret(1), &token, NOW + time::Duration::seconds(929)).is_ok()
        );
        let late = NOW + time::Duration::seconds(931);
        assert!(matches!(
            verify_access_token(&secret(1), &token, late),
            Err(AppError::Unauthorized)
        ));
    }

    #[test]
    fn token_signed_with_another_secret_is_rejected() {
        let (user, session) = ids();
        let token = issue_access_token(&secret(1), user, session, NOW);
        assert!(verify_access_token(&secret(2), &token, NOW).is_err());
    }

    #[test]
    fn alg_none_token_is_rejected() {
        use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
        let (user, session) = ids();
        let header = URL_SAFE_NO_PAD.encode(r#"{"alg":"none","typ":"JWT"}"#);
        let claims = URL_SAFE_NO_PAD.encode(format!(
            r#"{{"sub":"{}","sid":"{}","iat":{},"exp":{},"iss":"solaris","aud":"solaris"}}"#,
            user.0,
            session.0,
            NOW.unix_timestamp(),
            NOW.unix_timestamp() + 900
        ));
        for token in [format!("{header}.{claims}."), format!("{header}.{claims}")] {
            assert!(verify_access_token(&secret(1), &token, NOW).is_err());
        }
    }

    #[test]
    fn wrong_audience_or_issuer_is_rejected() {
        let (user, session) = ids();
        for (iss, aud) in [("solaris", "other"), ("other", "solaris")] {
            let claims = Claims {
                sub: user.0,
                sid: session.0,
                iat: NOW.unix_timestamp(),
                exp: NOW.unix_timestamp() + 900,
                iss: iss.to_owned(),
                aud: aud.to_owned(),
            };
            let token = jsonwebtoken::encode(
                &jsonwebtoken::Header::new(jsonwebtoken::Algorithm::HS256),
                &claims,
                &jsonwebtoken::EncodingKey::from_secret(secret(1).expose()),
            )
            .unwrap();
            assert!(
                verify_access_token(&secret(1), &token, NOW).is_err(),
                "{iss}/{aud}"
            );
        }
    }

    #[test]
    fn garbage_is_rejected() {
        for token in ["", "a.b.c", "not a token"] {
            assert!(verify_access_token(&secret(1), token, NOW).is_err());
        }
    }

    #[test]
    fn opaque_tokens_are_unique_and_43_chars() {
        let a = new_opaque_token();
        let b = new_opaque_token();
        assert_ne!(a.plain, b.plain);
        assert_eq!(a.plain.len(), 43);
        assert!(
            a.plain
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
        );
    }

    #[test]
    fn hash_opaque_matches_the_issued_hash() {
        let token = new_opaque_token();
        assert_eq!(hash_opaque(&token.plain), token.hash);
        assert_ne!(hash_opaque("other"), token.hash);
    }
}
