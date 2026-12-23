//! Anonymous checks the sign-up, reset and account forms make before they submit: username
//! availability (BG-ID-01), password strength (BG-ID-02) and a reset link's validity (BG-ID-03).
//! They tell the caller nothing the form's own submit would not, and each has a per-IP limit.

use std::net::IpAddr;

use kernel::{Actor, AppError};

use crate::{
    Rule,
    domain::{check_username, password_strength},
    rate_limit::ip_limit_key,
    store::{
        email_tokens::{self, Kind},
        users,
    },
    tokens::hash_opaque,
};
use serde::Serialize;
use utoipa::ToSchema;

use super::IdentityService;

/// Whether a username can be taken now (W-AUTH-03, W-ACCOUNT-01).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
pub struct UsernameAvailability {
    pub available: bool,
    /// Why not; `null` when `available`.
    pub reason: Option<UsernameProblem>,
}

/// Why a username cannot be taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum UsernameProblem {
    /// Not 3–30 characters of a–z, 0–9 and _ (after lowercasing).
    InvalidFormat,
    /// One of the reserved usernames.
    Reserved,
    /// Another account has it (verified or still waiting for its e-mail check), or an account
    /// deleted in the last 30 days had it (SR-29).
    Taken,
}

/// The strength preview of a password (W-AUTH-03, W-AUTH-08, W-ACCOUNT-01).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct PasswordStrength {
    /// zxcvbn's score, 0 (weakest) to 4.
    #[schema(minimum = 0, maximum = 4)]
    pub score: u8,
    /// The password would be accepted by register, reset and change: 10–128 characters and a
    /// score of at least 3 with these hints.
    pub ok: bool,
    /// The same message the server's `422` would give; `null` when `ok`.
    pub reason: Option<String>,
}

/// What the strength preview scores. The hints are only zxcvbn hints, never validated or stored.
#[derive(Debug, Clone)]
pub struct PasswordStrengthInput {
    pub password: String,
    /// The e-mail being registered (or the account's own); at most 254 characters.
    pub email: Option<String>,
    /// The username being registered (or the account's own); at most 30 characters.
    pub username: Option<String>,
}

/// The longest e-mail hint the strength preview takes (RFC 5321's path limit).
const EMAIL_HINT_MAX_CHARS: usize = 254;
/// The longest username hint: a username's own maximum.
const USERNAME_HINT_MAX_CHARS: usize = 30;

impl IdentityService {
    /// Whether `raw` could be registered or taken by a username change now (BG-ID-01). A
    /// logged-in caller's own current name is available. Format and reserved problems answer
    /// `available: false` with the reason, without a query. 60 checks a minute per IP.
    pub async fn username_available(
        &self,
        actor: Option<&Actor>,
        raw: &str,
        ip: IpAddr,
    ) -> Result<UsernameAvailability, AppError> {
        self.inner
            .limits
            .check(Rule::UsernameCheckPerIp, &ip_limit_key(ip))?;
        let not = |reason| UsernameAvailability {
            available: false,
            reason: Some(reason),
        };
        let username = match check_username(raw) {
            Ok(username) => username,
            Err(problem) => return Ok(not(problem)),
        };
        let mut conn = self.inner.db.acquire().await?;
        let except = actor.map(|actor| actor.id.0);
        if users::username_taken(&mut conn, username.as_str(), except).await?
            || self.username_held(&mut conn, username.as_str()).await?
        {
            return Ok(not(UsernameProblem::Taken));
        }
        Ok(UsernameAvailability {
            available: true,
            reason: None,
        })
    }

    /// The strength of a password as register, reset and change would judge it (BG-ID-02).
    /// Nothing is stored or logged. 60 previews a minute per IP.
    pub async fn password_strength(
        &self,
        input: PasswordStrengthInput,
        ip: IpAddr,
    ) -> Result<PasswordStrength, AppError> {
        self.inner
            .limits
            .check(Rule::PasswordStrengthPerIp, &ip_limit_key(ip))?;
        // Hints only: no format check, just the caps register would apply.
        let email = input.email.as_deref().map(str::trim).unwrap_or_default();
        if email.chars().count() > EMAIL_HINT_MAX_CHARS {
            return Err(AppError::Validation(
                "use an e-mail of at most 254 characters".to_owned(),
            ));
        }
        let username = input
            .username
            .as_deref()
            .map(str::to_ascii_lowercase)
            .unwrap_or_default();
        if username.chars().count() > USERNAME_HINT_MAX_CHARS {
            return Err(AppError::Validation(
                "use a username of at most 30 characters".to_owned(),
            ));
        }
        let hints: Vec<&str> = [email, username.as_str()]
            .into_iter()
            .filter(|hint| !hint.is_empty())
            .collect();
        Ok(password_strength(&input.password, &hints))
    }

    /// `Ok` when the reset link's token can still be used (unused, not expired, newest of its
    /// kind); the same `Validation` as `reset_password` otherwise (BG-ID-03). It never consumes,
    /// extends or invalidates the token, and shares the reset limit (30 a minute per IP).
    pub async fn check_reset_link(&self, token: &str, ip: IpAddr) -> Result<(), AppError> {
        self.inner
            .limits
            .check(Rule::ResetPerIp, &ip_limit_key(ip))?;
        let mut conn = self.inner.db.acquire().await?;
        // Read only: `reset_password` alone uses the link up.
        email_tokens::find_valid(
            &mut conn,
            Kind::ResetPassword,
            &hash_opaque(token),
            self.now(),
        )
        .await?
        .map(|_| ())
        .ok_or_else(super::recovery::invalid_link)
    }
}
