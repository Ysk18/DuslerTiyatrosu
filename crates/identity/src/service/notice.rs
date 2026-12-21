//! The suspension notice for a suspended user (BG-ID-04, FR-02.10, W-AUTH-09, M-AUTH-08).
//! `account_suspended` carries no data (the kernel is closed), so a client that got it proves who
//! it is once more, without a session, and reads the reason and the end here.

use std::net::IpAddr;

use kernel::AppError;
use serde::Serialize;
use time::OffsetDateTime;
use utoipa::ToSchema;

use super::IdentityService;
use crate::{
    domain::parse_email,
    password::verify_password,
    rate_limit::{Rule, ip_limit_key},
    store::{oauth, sessions, suspensions, users},
    tokens::hash_opaque,
};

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
        let user = match proof {
            SuspensionProof::RefreshToken(token) => self.refresh_token_owner(&token, ip).await?,
            SuspensionProof::Password { email, password } => {
                self.password_owner(&email, password, ip).await?
            }
            SuspensionProof::Google(id_token) => self.google_owner(&id_token, ip).await?,
        };
        let mut conn = self.inner.db.acquire().await?;
        let (reason, starts_at, ends_at) = suspensions::active(&mut conn, user, self.now())
            .await?
            .ok_or(AppError::NotFound)?;
        Ok(SuspensionNotice {
            reason,
            starts_at,
            ends_at,
        })
    }

    /// The owner of a current refresh token of a live session, as `refresh` would accept it,
    /// without rotating it. An old (rotated) token is `Unauthorized` and revokes nothing: this
    /// route issues nothing, so there is no reuse to stop.
    async fn refresh_token_owner(&self, token: &str, ip: IpAddr) -> Result<uuid::Uuid, AppError> {
        self.inner
            .limits
            .check(Rule::RefreshPerIp, &ip_limit_key(ip))?;
        let mut conn = self.inner.db.acquire().await?;
        let user = sessions::user_of_refresh_token(&mut conn, &hash_opaque(token), self.now())
            .await?
            .ok_or(AppError::Unauthorized)?;
        Self::verified(&mut conn, user).await
    }

    /// Login's checks without the session: its limits (a wrong password counts as a login
    /// failure), the dummy hash for an unknown e-mail, and the same `Unauthorized`.
    async fn password_owner(
        &self,
        email: &str,
        password: String,
        ip: IpAddr,
    ) -> Result<uuid::Uuid, AppError> {
        let limits = &self.inner.limits;
        limits.check(Rule::LoginPerIp, &ip_limit_key(ip))?;
        let email = parse_email(email).ok();
        let failure_key = email.as_ref().map(|email| email.key());
        if let Some(key) = &failure_key {
            limits.check(Rule::LoginFailuresPerEmail, key)?;
        }
        let mut conn = self.inner.db.acquire().await?;
        let user = match &email {
            Some(email) => users::find_by_email(&mut conn, email.as_str(), false).await?,
            None => None,
        };
        let stored = user.as_ref().and_then(|user| user.password_hash.clone());
        let ok = verify_password(password, stored).await?;
        let Some(user) = user.filter(|_| ok) else {
            return Err(AppError::Unauthorized);
        };
        if let Some(key) = &failure_key {
            limits.refund(Rule::LoginFailuresPerEmail, key);
        }
        if user.email_verified_at.is_none() {
            return Err(AppError::NotFound);
        }
        Ok(user.id)
    }

    /// The account linked to the Google account of `id_token`, after Google sign-in's limit.
    /// `NotFound` when Google sign-in is not configured, as on the Google routes.
    async fn google_owner(&self, id_token: &str, ip: IpAddr) -> Result<uuid::Uuid, AppError> {
        self.inner
            .limits
            .check(Rule::GooglePerIp, &ip_limit_key(ip))?;
        let google = self.verify_google(id_token).await?;
        let mut conn = self.inner.db.acquire().await?;
        let user = oauth::user_of(&mut conn, &google.subject)
            .await?
            .ok_or(AppError::Unauthorized)?;
        Self::verified(&mut conn, user).await
    }

    /// `user` when its e-mail is verified; `NotFound` otherwise (also a deleted account).
    async fn verified(
        conn: &mut sqlx::PgConnection,
        user: uuid::Uuid,
    ) -> Result<uuid::Uuid, AppError> {
        match users::find_by_id(conn, user).await? {
            Some(row) if row.email_verified_at.is_some() => Ok(row.id),
            _ => Err(AppError::NotFound),
        }
    }
}
