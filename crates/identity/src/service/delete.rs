//! Account deletion (identity auth spec §6.1, FR-01.19, ADR 0020).

use kernel::{Actor, AppError, Role};

use super::IdentityService;
use crate::{
    password::verify_password,
    rate_limit::Rule,
    store::{sessions, users},
};

/// How the user confirms: the password, or the username for an account without one.
#[derive(Debug, Default)]
pub struct DeleteAccountInput {
    pub password: Option<String>,
    pub username: Option<String>,
}

const ADMIN_REFUSED: &str =
    "an Admin account cannot be deleted; another Admin must remove the role first";

impl IdentityService {
    /// Deletes the caller's account at once: the `users` row goes, and the database removes
    /// their data in every area. Order: limit → Admin (`Conflict`) → confirmation
    /// (`Validation`). Publishes `SessionsRevoked` after commit. An account that is already gone
    /// (a concurrent delete of the same user won) is `Ok`: what the caller asked for holds.
    pub async fn delete_account(
        &self,
        actor: &Actor,
        input: DeleteAccountInput,
    ) -> Result<(), AppError> {
        self.inner
            .limits
            .check(Rule::AccountDeletePerUser, &actor.id.to_string())?;
        let user = {
            let mut conn = self.inner.db.acquire().await?;
            users::find_by_id(&mut conn, actor.id.0).await?
        };
        let Some(user) = user else {
            return Ok(());
        };
        if user.role() == Role::Admin {
            return Err(AppError::Conflict(ADMIN_REFUSED.to_owned()));
        }
        match &user.password_hash {
            Some(_) => {
                let password = input
                    .password
                    .ok_or_else(|| AppError::Validation("wrong password".to_owned()))?;
                if !verify_password(password, user.password_hash.clone()).await? {
                    return Err(AppError::Validation("wrong password".to_owned()));
                }
            }
            None => {
                let matches = input
                    .username
                    .is_some_and(|typed| typed.trim().eq_ignore_ascii_case(&user.username));
                if !matches {
                    return Err(AppError::Validation(
                        "the username does not match".to_owned(),
                    ));
                }
            }
        }

        let mut tx = self.inner.db.begin().await?;
        // The user row first (user → sessions → tokens, the order of every other writer), so a
        // racing refresh or login waits instead of deadlocking.
        match users::lock_for_delete(&mut tx, user.id).await? {
            None => return Ok(()),
            Some(Role::Admin) => return Err(AppError::Conflict(ADMIN_REFUSED.to_owned())),
            Some(_) => {}
        }
        let live = sessions::live_sessions(&mut tx, user.id).await?;
        // The statement itself refuses Admins too (defence in depth; the row lock above already
        // stops a promotion racing this request).
        if !users::delete_unless_admin(&mut tx, user.id).await? {
            return Err(AppError::Conflict(ADMIN_REFUSED.to_owned()));
        }
        tx.commit().await?;

        tracing::info!(user = %actor.id, "account deleted");
        if !live.is_empty() {
            self.publish_revoked(actor.id, live);
        }
        Ok(())
    }
}
