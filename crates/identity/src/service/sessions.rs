//! Login and sessions (identity auth spec §7, §8.2).

use std::net::IpAddr;

use kernel::{AppError, Role, SessionId};
use serde::Serialize;
use time::{Duration, OffsetDateTime};
use utoipa::ToSchema;
use uuid::Uuid;

use super::IdentityService;
use crate::{
    domain::parse_email,
    password::{hash_password, needs_rehash, verify_password},
    rate_limit::Rule,
    store::{sessions, suspensions, users},
    tokens::{ACCESS_TOKEN_SECS, issue_access_token, new_opaque_token},
};

/// A session ends 90 days after login, whatever happens.
pub(crate) const SESSION_LIFETIME: Duration = Duration::days(90);
/// A refresh token lives 30 days (the session slides while it is used).
pub(crate) const REFRESH_LIFETIME: Duration = Duration::days(30);
/// Longest `User-Agent` kept with a session.
const USER_AGENT_MAX: usize = 512;

pub struct LoginInput {
    pub email: String,
    pub password: String,
    pub user_agent: Option<String>,
    pub ip: IpAddr,
}

/// The role as clients see it (`Me.role`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum UserRole {
    User,
    Moderator,
    Admin,
}

impl From<Role> for UserRole {
    fn from(role: Role) -> Self {
        match role {
            Role::User => Self::User,
            Role::Moderator => Self::Moderator,
            Role::Admin => Self::Admin,
        }
    }
}

impl From<UserRole> for Role {
    fn from(role: UserRole) -> Self {
        match role {
            UserRole::User => Self::User,
            UserRole::Moderator => Self::Moderator,
            UserRole::Admin => Self::Admin,
        }
    }
}

/// The logged-in user's own account (spec §9.1).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct Me {
    pub id: Uuid,
    pub email: String,
    pub username: String,
    pub role: UserRole,
    /// `false` for Google-only accounts.
    pub has_password: bool,
    /// Always `false` until auth-google.
    pub google_linked: bool,
    /// Always `0` until auth-passkey.
    pub passkey_count: i64,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
}

impl From<&users::UserRow> for Me {
    fn from(user: &users::UserRow) -> Self {
        Self {
            id: user.id,
            email: user.email.clone(),
            username: user.username.clone(),
            role: user.role().into(),
            has_password: user.password_hash.is_some(),
            google_linked: false,
            passkey_count: 0,
            created_at: user.created_at,
        }
    }
}

/// What a login or refresh hands out. The HTTP layer decides where the refresh token goes
/// (cookie for the web, body for mobile).
#[derive(Debug, Clone)]
pub struct IssuedTokens {
    pub access_token: String,
    pub expires_in: i64,
    pub refresh_token: String,
    pub session: SessionId,
    pub user: Me,
}

impl IdentityService {
    /// Order of checks: limits → credentials → verified → suspended (spec §8.2). Unknown
    /// e-mail, missing password and wrong password all answer `Unauthorized` with the same
    /// message and cost (one argon2 verification).
    pub async fn login(&self, input: LoginInput) -> Result<IssuedTokens, AppError> {
        let limits = &self.inner.limits;
        limits.check(Rule::LoginPerIp, &input.ip.to_string())?;
        let email = parse_email(&input.email).ok();
        let failure_key = email
            .as_ref()
            .map_or_else(|| input.email.trim().to_lowercase(), |email| email.key());
        limits.peek(Rule::LoginFailuresPerEmail, &failure_key)?;

        let mut conn = self.inner.db.acquire().await?;
        let user = match &email {
            Some(email) => users::find_by_email(&mut conn, email.as_str(), false).await?,
            None => None,
        };
        let stored = user.as_ref().and_then(|user| user.password_hash.clone());
        let ok = verify_password(input.password.clone(), stored.clone()).await?;
        let Some(user) = user.filter(|_| ok) else {
            // Count the failure; the limit itself answers on the next attempt.
            let _ = limits.check(Rule::LoginFailuresPerEmail, &failure_key);
            return Err(AppError::Unauthorized);
        };
        if user.email_verified_at.is_none() {
            return Err(AppError::EmailNotVerified);
        }
        let now = self.now();
        if suspensions::is_active(&mut conn, user.id, now).await? {
            return Err(AppError::AccountSuspended);
        }
        if stored.as_deref().is_some_and(needs_rehash) {
            let rehashed = hash_password(input.password).await?;
            users::set_password_hash(&mut conn, user.id, &rehashed, now).await?;
        }
        drop(conn);
        self.start_session(&user, input.user_agent.as_deref()).await
    }

    /// A new session with its first refresh token, as after a login.
    pub(crate) async fn start_session(
        &self,
        user: &users::UserRow,
        user_agent: Option<&str>,
    ) -> Result<IssuedTokens, AppError> {
        let now = self.now();
        let session = Uuid::now_v7();
        let session_end = now + SESSION_LIFETIME;
        let refresh = new_opaque_token();
        let user_agent = user_agent.map(|agent| truncate(agent, USER_AGENT_MAX));

        let mut tx = self.inner.db.begin().await?;
        sessions::insert_session(&mut tx, session, user.id, now, session_end, user_agent).await?;
        sessions::insert_refresh_token(
            &mut tx,
            Uuid::now_v7(),
            session,
            &refresh.hash,
            now,
            (now + REFRESH_LIFETIME).min(session_end),
        )
        .await?;
        tx.commit().await?;

        let session = SessionId(session);
        Ok(IssuedTokens {
            access_token: issue_access_token(
                &self.inner.config.jwt_secret,
                user.user_id(),
                session,
                now,
            ),
            expires_in: ACCESS_TOKEN_SECS,
            refresh_token: refresh.plain,
            session,
            user: Me::from(user),
        })
    }
}

fn truncate(value: &str, max_chars: usize) -> &str {
    value
        .char_indices()
        .nth(max_chars)
        .map_or(value, |(index, _)| &value[..index])
}
