//! Anonymous checks the sign-up, reset and account forms make before they submit: username
//! availability (BG-ID-01), password strength (BG-ID-02) and a reset link's validity (BG-ID-03).
//! They tell the caller nothing the form's own submit would not, and each has a per-IP limit.

use std::net::IpAddr;

use kernel::{Actor, AppError};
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
    /// Another account has it (verified or still waiting for its e-mail check).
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
        // Contract placeholder (BG-ID-01): the check comes with the logic.
        let _ = (actor, raw, ip);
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
        // Contract placeholder (BG-ID-02): the scoring comes with the logic.
        let _ = (input, ip);
        Ok(PasswordStrength {
            score: 0,
            ok: false,
            reason: None,
        })
    }

    /// `Ok` when the reset link's token can still be used (unused, not expired, newest of its
    /// kind); the same `Validation` as `reset_password` otherwise (BG-ID-03). It never consumes,
    /// extends or invalidates the token, and shares the reset limit (30 a minute per IP).
    pub async fn check_reset_link(&self, token: &str, ip: IpAddr) -> Result<(), AppError> {
        // Contract placeholder (BG-ID-03): the token lookup comes with the logic.
        let _ = (token, ip);
        Ok(())
    }
}
