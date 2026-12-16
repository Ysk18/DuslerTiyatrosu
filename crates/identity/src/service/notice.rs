//! The suspension notice for a suspended user (BG-ID-04, FR-02.10, W-AUTH-09, M-AUTH-08).
//! `account_suspended` carries no data (the kernel is closed), so a client that got it proves who
//! it is once more, without a session, and reads the reason and the end here.

use std::net::IpAddr;

use kernel::AppError;
use serde::Serialize;
use time::OffsetDateTime;
use utoipa::ToSchema;

use super::IdentityService;

/// How the caller proves who they are. Exactly one, never logged.
#[derive(Clone)]
pub enum SuspensionProof {
    /// The web's refresh cookie or the app's refresh token: the current one of a live session.
    RefreshToken(String),
    /// After a login answered `account_suspended`: the same e-mail and password.
    Password { email: String, password: String },
    /// After a Google sign-in answered `account_suspended`: the same ID token.
    Google(String),
}

impl std::fmt::Debug for SuspensionProof {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Never print a token or a password.
        let kind = match self {
            Self::RefreshToken(_) => "RefreshToken",
            Self::Password { .. } => "Password",
            Self::Google(_) => "Google",
        };
        f.debug_tuple("SuspensionProof").field(&kind).finish()
    }
}

/// The suspension the caller is under (FR-02.10).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct SuspensionNotice {
    /// The reason staff gave (1–1000 characters). Plain text.
    pub reason: String,
    #[serde(with = "time::serde::rfc3339")]
    pub starts_at: OffsetDateTime,
    /// `null`: no end date (only an Admin can give one).
    #[serde(with = "time::serde::rfc3339::option")]
    pub ends_at: Option<OffsetDateTime>,
}

impl IdentityService {
    /// The active suspension of the account `proof` identifies. Never issues tokens and never
    /// starts, rotates or ends a session. `Unauthorized` when the proof fails (with login's,
    /// refresh's or Google's limits and answers), `NotFound` when the account is not suspended
    /// now or not verified.
    pub async fn suspension_notice(
        &self,
        proof: SuspensionProof,
        ip: IpAddr,
    ) -> Result<SuspensionNotice, AppError> {
        // Contract placeholder (BG-ID-04): the proofs and the lookup come with the logic.
        let _ = (proof, ip);
        Err(AppError::NotFound)
    }
}
