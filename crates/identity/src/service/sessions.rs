//! Login and sessions (identity auth spec §7, §8.2).

use std::net::IpAddr;

use kernel::{Actor, AppError, DomainEvent, Role, SessionId, UserId};
use serde::{Deserialize, Serialize};
use time::{Duration, OffsetDateTime};
use utoipa::ToSchema;
use uuid::Uuid;

use super::{IdentityService, resolver::session_access};
use crate::{
    domain::{Email, parse_email},
    password::{hash_password, needs_rehash, verify_password},
    rate_limit::{RateLimiter, Rule, ip_limit_key},
    store::{oauth, sessions, suspensions, users},
    tokens::{ACCESS_TOKEN_SECS, hash_opaque, issue_access_token, new_opaque_token},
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

/// The client a session is made for (spec §7.3), stored with the session: the app sends
/// `X-Client: mobile` and gets the refresh token in the body; everything else is the web, with
/// the refresh token in an `HttpOnly` cookie. Only an app session may issue a web hand-off code
/// (SEC-ID-05).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionClient {
    Web,
    Mobile,
}

impl SessionClient {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Web => "web",
            Self::Mobile => "mobile",
        }
    }
}

/// The role as clients see it (`Me.role`); also the role an Admin gives (`PUT
/// /api/admin/users/{id}/role`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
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
    /// Whether a Google account is linked (sign in with Google, `POST /api/auth/google/link`).
    pub google_linked: bool,
    /// The linked Google account's address, shown in the account settings; `null` when none is
    /// linked. It may differ from `email`, the account's own address.
    pub google_email: Option<String>,
    /// Always `0`: passkeys are not built (ADR 0032).
    pub passkey_count: i64,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    /// The country of "Where to watch": an ISO 3166-1 alpha-2 code, `TR` for a new account
    /// (FR-05.10). Clients pass it to `GET /api/films/{id}?country=`.
    #[schema(example = "TR")]
    pub country: String,
    /// When the password was last set (register, change, reset). `null`: no password (Google-only)
    /// or set before this was recorded (2026-12).
    #[serde(with = "time::serde::rfc3339::option")]
    pub password_changed_at: Option<OffsetDateTime>,
}

impl From<&users::UserRow> for Me {
    fn from(user: &users::UserRow) -> Self {
        Self {
            id: user.id,
            email: user.email.clone(),
            username: user.username.clone(),
            role: user.role().into(),
            has_password: user.password_hash.is_some(),
            google_linked: user.google_email.is_some(),
            google_email: user.google_email.clone(),
            passkey_count: 0,
            created_at: user.created_at,
            country: user.country.clone(),
            password_changed_at: user.password_changed_at,
        }
    }
}

/// What a new session is created on, re-checked under the user row lock in `start_session` so a
/// password change, reset or "log out of all devices" that commits meanwhile cannot miss it.
pub(crate) enum SessionProof {
    /// The password hash the login verified: it must still be the stored one.
    PasswordHash(String),
    /// The session that issued a hand-off code: it must still pass `session_access`.
    IssuingSession(SessionId),
    /// The Google account (`sub`) that signed in: it must still be linked to the user, so an
    /// unlink that commits meanwhile cannot miss it.
    GoogleLink(String),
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

/// The limits one login attempt counted (SEC-61, ADR 0035), given back by [`Self::succeeded`]
/// once the credentials are right: only failures count.
pub(crate) struct LoginAttempt {
    limits: RateLimiter,
    failures: Vec<(Rule, String)>,
}

impl LoginAttempt {
    pub(crate) fn succeeded(self) {
        self.limits.refund_all(&self.failures);
    }
}

impl IdentityService {
    /// Counts a password attempt for `email` from `ip` before the password is verified, so
    /// concurrent guesses cannot all slip under the limits. Only failures count, per IP too, so
    /// a classroom behind one address can log in (SR-07). Only a well-formed address (at most
    /// 254 characters) becomes a per-e-mail key; malformed input cannot match an account and is
    /// throttled by `LoginPerIp` alone. Failures count per e-mail and address together, so
    /// someone else's failures do not keep the owner out, and per e-mail from every address up
    /// to a ceiling (SR-10). A refused attempt counts in none of the rules.
    pub(crate) fn count_login_attempt(
        &self,
        email: Option<&Email>,
        ip: IpAddr,
    ) -> Result<LoginAttempt, AppError> {
        let limits = &self.inner.limits;
        let address = ip_limit_key(ip);
        let mut failures = Vec::with_capacity(3);
        if let Some(email) = email {
            failures.push((
                Rule::LoginFailuresPerEmailIp,
                format!("{} {address}", email.key()),
            ));
            failures.push((Rule::LoginFailuresPerEmail, email.key()));
        }
        failures.push((Rule::LoginPerIp, address));
        limits.check_all(&failures)?;
        Ok(LoginAttempt {
            limits: limits.clone(),
            failures,
        })
    }

    /// A login for the web (see [`Self::login_from`]).
    pub async fn login(&self, input: LoginInput) -> Result<IssuedTokens, AppError> {
        self.login_from(SessionClient::Web, input).await
    }

    /// A login whose session is recorded as made for `client` (the HTTP route passes the
    /// `X-Client` header's answer). Order of checks: limits → credentials → verified → suspended
    /// (spec §8.2). Unknown e-mail, missing password and wrong password all answer
    /// `Unauthorized` with the same message and cost (one argon2 verification).
    pub async fn login_from(
        &self,
        client: SessionClient,
        input: LoginInput,
    ) -> Result<IssuedTokens, AppError> {
        let email = parse_email(&input.email).ok();
        let attempt = self.count_login_attempt(email.as_ref(), input.ip)?;
        let mut conn = self.inner.db.acquire().await?;
        let user = match &email {
            Some(email) => users::find_by_email(&mut conn, email.as_str(), false).await?,
            None => None,
        };
        let stored = user.as_ref().and_then(|user| user.password_hash.clone());
        let ok = verify_password(input.password.clone(), stored.clone()).await?;
        let Some(user) = user.filter(|_| ok) else {
            return Err(AppError::Unauthorized);
        };
        attempt.succeeded();
        if user.email_verified_at.is_none() {
            return Err(AppError::EmailNotVerified);
        }
        let now = self.now();
        if suspensions::is_active(&mut conn, user.id, now).await? {
            return Err(AppError::AccountSuspended);
        }
        // `ok` implies a stored hash.
        let mut verified_hash = stored.unwrap_or_default();
        if needs_rehash(&verified_hash) {
            let rehashed = hash_password(input.password).await?;
            // Only over the hash just verified: a password change or reset that committed
            // meanwhile wins, and this login with the old password fails.
            if !users::replace_password_hash(&mut conn, user.id, &verified_hash, &rehashed, now)
                .await?
            {
                return Err(AppError::Unauthorized);
            }
            verified_hash = rehashed;
        }
        drop(conn);
        self.start_session(
            &user,
            input.user_agent.as_deref(),
            client,
            SessionProof::PasswordHash(verified_hash),
        )
        .await
    }

    /// A new session with its first refresh token, as after a login, recorded as made for
    /// `client` (the transport its refresh token goes out with). `proof` is re-checked under the
    /// user row lock; a deleted user or a stale proof is `Unauthorized`.
    pub(crate) async fn start_session(
        &self,
        user: &users::UserRow,
        user_agent: Option<&str>,
        client: SessionClient,
        proof: SessionProof,
    ) -> Result<IssuedTokens, AppError> {
        let now = self.now();
        let session = Uuid::now_v7();
        let session_end = now + SESSION_LIFETIME;
        let refresh = new_opaque_token();
        let user_agent = user_agent.map(|agent| truncate(agent, USER_AGENT_MAX));

        let mut tx = self.inner.db.begin().await?;
        // User row first (`FOR SHARE`): a deletion, password change, reset or logout-all either
        // committed before (the proof below fails) or waits and then sees this session.
        let Some(stored) = users::lock_for_new_session(&mut tx, user.id).await? else {
            return Err(AppError::Unauthorized);
        };
        // A hand-off code's session lives only as long as the app session that issued it
        // (ADR 0036); a login has no parent.
        let mut parent = None;
        match proof {
            SessionProof::PasswordHash(verified) => {
                if stored.as_deref() != Some(verified.as_str()) {
                    return Err(AppError::Unauthorized);
                }
            }
            SessionProof::IssuingSession(issuer) => {
                session_access(&mut tx, user.user_id(), issuer, now).await?;
                parent = Some(issuer.0);
            }
            SessionProof::GoogleLink(subject) => {
                if oauth::user_of(&mut tx, &subject).await? != Some(user.id) {
                    return Err(AppError::Unauthorized);
                }
            }
        }
        sessions::insert_session(
            &mut tx,
            session,
            user.id,
            now,
            session_end,
            user_agent,
            client.as_str(),
            parent,
        )
        .await?;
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

impl IdentityService {
    /// Rotates the refresh token (spec §7.2). A token that was already used revokes its whole
    /// session (`refresh_reuse`) and answers `Unauthorized`; so does an expired token or session,
    /// a deleted user or an e-mail that is no longer verified. A suspended user gets
    /// `AccountSuspended`. Only failed refreshes count against the IP's limit (SR-07), and only
    /// after the lookup: a valid token rotates even when its address used up the budget, and a
    /// failure past the budget answers `RateLimited`. The lookup is one indexed hash, no
    /// password hash, so trying it first costs nothing an attacker could use.
    pub async fn refresh(&self, refresh_token: &str, ip: IpAddr) -> Result<IssuedTokens, AppError> {
        let rotated = self.rotate_refresh(refresh_token).await;
        match rotated {
            Err(AppError::Unauthorized) => {
                self.charge_failed_refresh(ip)?;
                Err(AppError::Unauthorized)
            }
            other => other,
        }
    }

    /// Counts a refresh token that did not work (a refresh or a suspension notice) against its
    /// address's `RefreshPerIp` budget; past the budget the caller answers `RateLimited`.
    pub(super) fn charge_failed_refresh(&self, ip: IpAddr) -> Result<(), AppError> {
        self.inner
            .limits
            .check(Rule::RefreshPerIp, &ip_limit_key(ip))
    }

    /// [`Self::refresh`] before its limit.
    async fn rotate_refresh(&self, refresh_token: &str) -> Result<IssuedTokens, AppError> {
        let now = self.now();
        let hash = hash_opaque(refresh_token);
        let mut tx = self.inner.db.begin().await?;
        // Lock order user → session → token, as account deletion and the clean-up's cascade take
        // them, so a refresh racing either waits instead of deadlocking.
        let Some((session_id, user_id)) = sessions::session_of_refresh(&mut tx, &hash).await?
        else {
            return Err(AppError::Unauthorized);
        };
        if !users::lock_against_delete(&mut tx, user_id).await?
            || !sessions::lock(&mut tx, session_id).await?
        {
            return Err(AppError::Unauthorized);
        }
        let row = sessions::find_refresh_for_update(&mut tx, &hash)
            .await?
            .ok_or(AppError::Unauthorized)?;

        if row.used_at.is_some() {
            // With the web sessions its hand-off codes made (ADR 0036).
            let revoked = sessions::revoke(&mut tx, row.session_id, "refresh_reuse", now).await?;
            tx.commit().await?;
            tracing::warn!(session = %row.session_id, "refresh token reuse; session revoked");
            if !revoked.is_empty() {
                self.publish_revoked(UserId(row.user_id), revoked);
            }
            return Err(AppError::Unauthorized);
        }
        if row.token_expires_at <= now {
            return Err(AppError::Unauthorized);
        }
        // The resolver's checks: session alive, e-mail verified, not suspended.
        session_access(&mut tx, UserId(row.user_id), SessionId(row.session_id), now).await?;
        let user = users::find_by_id(&mut tx, row.user_id)
            .await?
            .ok_or(AppError::Unauthorized)?;

        let next = new_opaque_token();
        sessions::rotate(
            &mut tx,
            row.id,
            Uuid::now_v7(),
            row.session_id,
            &next.hash,
            now,
            (now + REFRESH_LIFETIME).min(row.session_expires_at),
        )
        .await?;
        tx.commit().await?;

        let session = SessionId(row.session_id);
        Ok(IssuedTokens {
            access_token: issue_access_token(
                &self.inner.config.jwt_secret,
                user.user_id(),
                session,
                now,
            ),
            expires_in: ACCESS_TOKEN_SECS,
            refresh_token: next.plain,
            session,
            user: Me::from(&user),
        })
    }

    /// Ends the session of `refresh_token`, and the web sessions its hand-off codes made (ADR
    /// 0036). Idempotent: no token, an unknown one or an already ended session is still `Ok`.
    pub async fn logout(&self, refresh_token: Option<&str>) -> Result<(), AppError> {
        let Some(token) = refresh_token else {
            return Ok(());
        };
        let mut tx = self.inner.db.begin().await?;
        let Some((session, user)) =
            sessions::session_of_refresh(&mut tx, &hash_opaque(token)).await?
        else {
            return Ok(());
        };
        // User → session first, the order of a refresh: the revocation below then takes the
        // children after their parent, as a reuse revocation does, so the two cannot deadlock.
        if !users::lock_against_delete(&mut tx, user).await?
            || !sessions::lock(&mut tx, session).await?
        {
            return Ok(());
        }
        let revoked = sessions::revoke(&mut tx, session, "logout", self.now()).await?;
        tx.commit().await?;
        if !revoked.is_empty() {
            self.publish_revoked(UserId(user), revoked);
        }
        Ok(())
    }

    /// "Log out of all devices": every session of the caller, the current one included.
    pub async fn logout_all(&self, actor: &Actor) -> Result<(), AppError> {
        self.revoke_sessions(actor.id, "logout_all", None).await
    }

    /// Revokes the user's live sessions except `keep` and publishes them once (after commit).
    pub(crate) async fn revoke_sessions(
        &self,
        user: UserId,
        reason: &str,
        keep: Option<SessionId>,
    ) -> Result<(), AppError> {
        let mut tx = self.inner.db.begin().await?;
        // User row first, so a session being created right now is either revoked too or waits.
        users::lock(&mut tx, user.0).await?;
        let revoked =
            sessions::revoke_all(&mut tx, user.0, reason, self.now(), keep.map(|s| s.0)).await?;
        tx.commit().await?;
        if !revoked.is_empty() {
            self.publish_revoked(user, revoked);
        }
        Ok(())
    }

    /// `SessionsRevoked` closes the sockets of those sessions (spec §10.4). Call after commit.
    pub(crate) fn publish_revoked(&self, user: UserId, sessions: Vec<Uuid>) {
        self.inner.events.publish(DomainEvent::SessionsRevoked {
            user,
            sessions: sessions.into_iter().map(SessionId).collect(),
        });
    }
}

fn truncate(value: &str, max_chars: usize) -> &str {
    value
        .char_indices()
        .nth(max_chars)
        .map_or(value, |(index, _)| &value[..index])
}
