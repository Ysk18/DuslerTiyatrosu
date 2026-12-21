//! Register, verify and resend (identity auth spec §6, §8.1).

use std::net::IpAddr;

use kernel::AppError;
use time::Duration;
use uuid::Uuid;

use super::IdentityService;
use crate::{
    domain::{check_password, parse_email, parse_username},
    mail::{already_registered_mail, verify_email_mail},
    password::hash_password,
    rate_limit::{Rule, ip_limit_key},
    store::{
        email_tokens::{self, Kind},
        tombstones, unique_violation, users,
    },
    tokens::{hash_opaque, new_opaque_token},
    tombstone::held_since,
};

/// Verification links work for 24 hours.
pub(crate) const VERIFY_LINK_LIFETIME: Duration = Duration::hours(24);

pub struct RegisterInput {
    pub email: String,
    pub username: String,
    pub password: String,
    pub ip: IpAddr,
}

impl IdentityService {
    /// `Ok` for every e-mail case (no enumeration); `Conflict` when the username belongs to
    /// another account or to one deleted in the last 30 days; `Validation` for malformed input or
    /// a weak password. An address whose account was deleted in the last 30 days gets the same
    /// `Ok` and nothing is created or sent (SR-29, ADR 0036).
    pub async fn register(&self, input: RegisterInput) -> Result<(), AppError> {
        let limits = &self.inner.limits;
        limits.check(Rule::RegisterPerIp, &ip_limit_key(input.ip))?;
        let email = parse_email(&input.email)?;
        let username = parse_username(&input.username)?;
        check_password(&input.password, &email, &username)?;
        // Hash before looking anything up, so every branch costs the same.
        let password_hash = hash_password(input.password).await?;
        let now = self.now();

        let mut tx = self.inner.db.begin().await?;
        let existing = users::find_by_email(&mut tx, email.as_str(), true).await?;
        let pending = existing
            .as_ref()
            .filter(|user| user.email_verified_at.is_none())
            .map(|user| user.id);
        // Checked first: a taken username is 409 whatever the e-mail, so the answer never tells
        // whether the e-mail has a verified account.
        if users::username_taken(&mut tx, username.as_str(), pending).await?
            || self.username_held(&mut tx, username.as_str()).await?
        {
            return Err(AppError::Conflict("that username is taken".to_owned()));
        }
        if let Some(user) = existing.filter(|user| user.email_verified_at.is_some()) {
            tx.rollback().await?;
            // The notice shares the resend budget of the address (spec §6, SEC-ID-06).
            if limits.check(Rule::ResendPerEmail, &email.key()).is_ok() {
                let base = &self.inner.config.public_base_url;
                self.send_mail(already_registered_mail(
                    &user.email,
                    &user.username,
                    &base.link("/login"),
                    &base.link("/forgot-password"),
                ))
                .await;
            }
            return Ok(());
        }
        // Deleted in the last 30 days (SR-29): the answer of an address with an account, but no
        // mail, as the account it would point to is gone.
        let email_hash = self.tombstone_hasher().email(&email.key());
        if tombstones::email_held(&mut tx, &email_hash, held_since(now)).await? {
            tx.rollback().await?;
            return Ok(());
        }
        // A verification mail spends the address's resend budget too, so registering the same
        // address again and again cannot flood its inbox (SR-32, #285). Over it, nothing changes:
        // the pending account and the link it was sent stay as they are.
        if limits.check(Rule::ResendPerEmail, &email.key()).is_err() {
            tx.rollback().await?;
            return Ok(());
        }
        if let Some(pending) = pending {
            users::delete(&mut tx, pending).await?;
        }

        let id = Uuid::now_v7();
        if let Err(error) = users::insert(
            &mut tx,
            id,
            email.as_str(),
            username.as_str(),
            &password_hash,
            now,
        )
        .await
        {
            return match unique_violation(&error).as_deref() {
                Some("users_username_key") => {
                    Err(AppError::Conflict("that username is taken".to_owned()))
                }
                // A concurrent registration with the same e-mail won; answer the same.
                Some("users_email_key") => Ok(()),
                _ => Err(error.into()),
            };
        }
        let token = new_opaque_token();
        email_tokens::insert(
            &mut tx,
            id,
            Kind::VerifyEmail,
            &token.hash,
            now,
            now + VERIFY_LINK_LIFETIME,
        )
        .await?;
        tx.commit().await?;

        let link = self.verify_link(&token.plain);
        self.send_mail(verify_email_mail(email.as_str(), username.as_str(), &link))
            .await;
        Ok(())
    }

    /// Marks the e-mail verified. Unknown, used or expired link → `Validation`.
    pub async fn verify_email(&self, token: &str) -> Result<(), AppError> {
        let now = self.now();
        let invalid = || AppError::Validation("invalid or expired link".to_owned());
        let hash = hash_opaque(token);
        let mut tx = self.inner.db.begin().await?;
        // User row first, then the token: the lock order of account deletion (spec §22).
        let user = email_tokens::find_valid(&mut tx, Kind::VerifyEmail, &hash, now)
            .await?
            .ok_or_else(invalid)?;
        if !users::lock(&mut tx, user).await? {
            return Err(invalid());
        }
        if email_tokens::consume(&mut tx, Kind::VerifyEmail, &hash, now).await? != Some(user) {
            return Err(invalid());
        }
        users::mark_verified(&mut tx, user, now).await?;
        tx.commit().await?;
        Ok(())
    }

    /// `Ok` for a well-formed e-mail (`RateLimited` over the IP's budget); sends a new link only
    /// to an unverified account and within the e-mail's budget (silent when over it).
    pub async fn resend_verification(&self, email: &str, ip: IpAddr) -> Result<(), AppError> {
        let email = parse_email(email)?;
        let limits = &self.inner.limits;
        // As for forgot: `429` for the address's budget (SR-07), silence for the e-mail's.
        limits.check(Rule::ResendPerIp, &ip_limit_key(ip))?;
        if limits.check(Rule::ResendPerEmail, &email.key()).is_err() {
            return Ok(());
        }
        let now = self.now();
        let mut tx = self.inner.db.begin().await?;
        let Some(user) = users::find_by_email(&mut tx, email.as_str(), true).await? else {
            return Ok(());
        };
        if user.email_verified_at.is_some() {
            return Ok(());
        }
        email_tokens::invalidate(&mut tx, user.id, Kind::VerifyEmail, now).await?;
        let token = new_opaque_token();
        email_tokens::insert(
            &mut tx,
            user.id,
            Kind::VerifyEmail,
            &token.hash,
            now,
            now + VERIFY_LINK_LIFETIME,
        )
        .await?;
        tx.commit().await?;

        let link = self.verify_link(&token.plain);
        self.send_mail(verify_email_mail(&user.email, &user.username, &link))
            .await;
        Ok(())
    }

    fn verify_link(&self, token: &str) -> String {
        self.inner
            .config
            .public_base_url
            .link(&format!("/verify-email#token={token}"))
    }
}
