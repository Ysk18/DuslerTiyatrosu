//! The confirmation a sensitive action asks for in the same request: account deletion (spec
//! §6.1), a staff role change (ADR 0037, SR-08) and, with its own answer, a password change.
//! Wrong ones count per session, with a ceiling per user (SR-01, ADR 0038).

use kernel::{Actor, AppError};

use super::IdentityService;
use crate::{
    password::verify_password,
    rate_limit::{RateLimiter, Rule},
    store::users::UserRow,
};

/// What the caller sent to confirm: the account's password, or for an account without one
/// (Google-only) a Google ID token of its own linked Google account, issued at most 10 minutes
/// ago. No `Debug`: it carries a password.
#[derive(Default, Clone)]
pub struct Confirmation {
    pub password: Option<String>,
    pub google_id_token: Option<String>,
}

/// The budgets one confirmation counted, given back by [`Self::succeeded`] once it is right:
/// only failures count.
pub(crate) struct ConfirmAttempt {
    limits: RateLimiter,
    failures: [(Rule, String); 2],
}

impl ConfirmAttempt {
    pub(crate) fn succeeded(self) {
        self.limits.refund_all(&self.failures);
    }
}

impl IdentityService {
    /// Counts a confirmation by `actor` before it is checked, so concurrent guesses cannot all
    /// slip under the limits: five failures in 15 minutes per session (password change, account
    /// deletion and role change together) and 50 an hour per user from every session. Per
    /// session, so failures of a session someone else holds never refuse the owner's (SR-01);
    /// one session alone stays under the ceiling. A refused attempt counts in neither.
    pub(crate) fn count_confirmation(&self, actor: &Actor) -> Result<ConfirmAttempt, AppError> {
        let limits = &self.inner.limits;
        let failures = [
            (Rule::ConfirmFailuresPerSession, actor.session.0.to_string()),
            (Rule::ConfirmFailuresPerUser, actor.id.0.to_string()),
        ];
        limits.check_all(&failures)?;
        Ok(ConfirmAttempt {
            limits: limits.clone(),
            failures,
        })
    }

    /// Checks `confirmation` against `user` (the account of `actor`), counted by
    /// [`Self::count_confirmation`]: an account with a password needs it
    /// (`Validation("wrong password")` when missing or wrong, whatever else was sent); one
    /// without needs a fresh token of its linked Google account (`confirm_with_google`).
    pub(crate) async fn confirm_credential(
        &self,
        actor: &Actor,
        user: &UserRow,
        confirmation: Confirmation,
    ) -> Result<(), AppError> {
        let attempt = self.count_confirmation(actor)?;
        let wrong = || AppError::Validation("wrong password".to_owned());
        match &user.password_hash {
            Some(hash) => {
                let password = confirmation.password.ok_or_else(wrong)?;
                if !verify_password(password, Some(hash.clone())).await? {
                    return Err(wrong());
                }
            }
            None => {
                self.confirm_with_google(user.id, confirmation.google_id_token.as_deref())
                    .await?;
            }
        }
        attempt.succeeded();
        Ok(())
    }
}
