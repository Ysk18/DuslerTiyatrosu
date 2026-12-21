//! Password forgot / reset (identity auth spec §8.5).

use std::net::IpAddr;

use kernel::AppError;
use time::Duration;

use super::IdentityService;
use crate::{
    domain::{check_password, parse_email, parse_username},
    mail::{password_changed_mail, reset_password_mail},
    password::hash_password,
    rate_limit::{Rule, ip_limit_key},
    store::{
        email_tokens::{self, Kind},
        oauth, sessions, users,
    },
    tokens::{hash_opaque, new_opaque_token},
};

/// Reset links work for 30 minutes.
pub(crate) const RESET_LINK_LIFETIME: Duration = Duration::minutes(30);

pub(super) fn invalid_link() -> AppError {
    AppError::Validation("invalid or expired link".to_owned())
}

impl IdentityService {
    /// `Ok` for a well-formed e-mail (no enumeration); `Validation` only for a malformed one,
    /// `RateLimited` over the IP's budget. Sends a reset link (E-03) to any existing account,
    /// verified or not, with or without a password, within the e-mail's budget (silent when over
    /// it). A new link invalidates the older ones.
    pub async fn forgot_password(&self, email: &str, ip: IpAddr) -> Result<(), AppError> {
        let email = parse_email(email)?;
        let limits = &self.inner.limits;
        // The address's budget says so (`429`, SR-07); only the e-mail's stays silent, so the
        // answer never tells whether an account exists.
        limits.check(Rule::ForgotPerIp, &ip_limit_key(ip))?;
        if limits.check(Rule::ForgotPerEmail, &email.key()).is_err() {
            return Ok(());
        }
        let now = self.now();
        // Made for every request: both answers do the same work up to the one statement below.
        let token = new_opaque_token();
        let mut conn = self.inner.db.acquire().await?;
        let issued = email_tokens::issue_reset_token(
            &mut conn,
            email.as_str(),
            &token.hash,
            now,
            now + RESET_LINK_LIFETIME,
        )
        .await?;
        drop(conn);
        let Some((to, username)) = issued else {
            return Ok(());
        };
        let link = self
            .inner
            .config
            .public_base_url
            .link(&format!("/reset-password#token={}", token.plain));
        self.send_mail(reset_password_mail(&to, &username, &link))
            .await;
        Ok(())
    }

    /// Sets a new password with a reset link: `Validation` for an unknown, used or expired link
    /// or a weak password (the link stays usable then). In one transaction: uses up the link and
    /// any other reset link of the user, stores the hash, marks the e-mail verified (the link
    /// proves the address), removes the Google link and revokes every session. The link goes
    /// because the inbox is the proof that outranks a session: one someone else made with a
    /// session would otherwise sign them in again at once (SR-01, ADR 0038). Then publishes
    /// `SessionsRevoked` and sends the "password changed" mail (E-04).
    pub async fn reset_password(
        &self,
        token: &str,
        new_password: String,
        ip: IpAddr,
    ) -> Result<(), AppError> {
        self.inner
            .limits
            .check(Rule::ResetPerIp, &ip_limit_key(ip))?;
        let hash = hash_opaque(token);
        let user = {
            let mut conn = self.inner.db.acquire().await?;
            let id = email_tokens::find_valid(&mut conn, Kind::ResetPassword, &hash, self.now())
                .await?
                .ok_or_else(invalid_link)?;
            users::find_by_id(&mut conn, id)
                .await?
                .ok_or_else(invalid_link)?
        };
        let email = parse_email(&user.email)?;
        check_password(&new_password, &email, &parse_username(&user.username)?)?;
        let password_hash = hash_password(new_password).await?;

        let now = self.now();
        let mut tx = self.inner.db.begin().await?;
        // User first, as account deletion does, so the two never deadlock.
        if !users::lock(&mut tx, user.id).await? {
            return Err(invalid_link());
        }
        // The link is used up here, atomically: of two concurrent resets only one gets it.
        if email_tokens::consume(&mut tx, Kind::ResetPassword, &hash, now).await? != Some(user.id) {
            return Err(invalid_link());
        }
        email_tokens::invalidate(&mut tx, user.id, Kind::ResetPassword, now).await?;
        users::set_password_hash(&mut tx, user.id, &password_hash, now).await?;
        users::mark_verified(&mut tx, user.id, now).await?;
        // After the user row lock, as unlink does; a Google sign-in's new session re-checks the
        // link under that lock, so none can start from the removed link.
        let unlinked = oauth::delete_for_user(&mut tx, user.id).await?;
        let revoked = sessions::revoke_all(&mut tx, user.id, "password_reset", now, None).await?;
        tx.commit().await?;
        if unlinked {
            tracing::info!(user = %user.id, "Google account unlinked by a password reset");
        }
        if !revoked.is_empty() {
            self.publish_revoked(user.user_id(), revoked);
        }

        let reset_url = self.inner.config.public_base_url.link("/forgot-password");
        self.send_mail(password_changed_mail(
            &user.email,
            &user.username,
            now,
            &reset_url,
        ))
        .await;
        Ok(())
    }
}
