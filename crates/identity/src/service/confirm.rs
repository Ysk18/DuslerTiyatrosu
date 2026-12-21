//! The confirmation a sensitive action asks for in the same request: account deletion (spec
//! §6.1) and a staff role change (ADR 0037, SR-08).

use kernel::AppError;

use super::IdentityService;
use crate::{password::verify_password, store::users::UserRow};

/// What the caller sent to confirm: the account's password, or for an account without one
/// (Google-only) a Google ID token of its own linked Google account, issued at most 10 minutes
/// ago. No `Debug`: it carries a password.
#[derive(Default, Clone)]
pub struct Confirmation {
    pub password: Option<String>,
    pub google_id_token: Option<String>,
}

impl IdentityService {
    /// Checks `confirmation` against `user` exactly as account deletion does: an account with a
    /// password needs it (`Validation("wrong password")` when missing or wrong, whatever else was
    /// sent); one without needs a fresh token of its linked Google account
    /// (`confirm_with_google`).
    pub(crate) async fn confirm_credential(
        &self,
        user: &UserRow,
        confirmation: Confirmation,
    ) -> Result<(), AppError> {
        let wrong = || AppError::Validation("wrong password".to_owned());
        match &user.password_hash {
            Some(hash) => {
                let password = confirmation.password.ok_or_else(wrong)?;
                if !verify_password(password, Some(hash.clone())).await? {
                    return Err(wrong());
                }
                Ok(())
            }
            None => {
                self.confirm_with_google(user.id, confirmation.google_id_token.as_deref())
                    .await
            }
        }
    }
}
