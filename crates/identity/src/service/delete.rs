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
    /// (`Validation`). Publishes `SessionsRevoked` after commit.
    pub async fn delete_account(
        &self,
        actor: &Actor,
        input: DeleteAccountInput,
    ) -> Result<(), AppError> {
        self.inner
            .limits
            .check(Rule::AccountDeletePerUser, &actor.id.to_string())?;
        let user = self.current_user(actor).await?;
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
        let live = sessions::live_sessions(&mut tx, user.id).await?;
        // The statement itself refuses Admins, so a promotion racing this request cannot lose
        // the platform an Admin.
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
