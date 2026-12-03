//! Operator tasks run on the server, never reachable from HTTP (identity auth spec §6.2).

use kernel::{AppError, Role};
use sqlx::PgPool;

use crate::{
    domain::parse_email,
    store::{role_changes, suspensions, users},
};

/// What `grant_admin` did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GrantAdmin {
    Granted,
    AlreadyAdmin,
}

/// Server-side administration for the operator (`services/api` binary `grant_admin`). No route
/// uses it: through the API, only an Admin can give the Admin role (FR-04.3, FR-04.9).
pub struct Operator {
    db: PgPool,
}

impl Operator {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    /// Makes the account with `email` an Admin. Idempotent. `NotFound` for an unknown e-mail,
    /// `Validation` for a malformed or unverified one.
    pub async fn grant_admin(&self, email: &str) -> Result<GrantAdmin, AppError> {
        let email = parse_email(email)?;
        let mut tx = self.db.begin().await?;
        let user = users::find_by_email(&mut tx, email.as_str(), true)
            .await?
            .ok_or(AppError::NotFound)?;
        if user.email_verified_at.is_none() {
            return Err(AppError::Validation(
                "the account's e-mail address is not verified".to_owned(),
            ));
        }
        if user.role() == Role::Admin {
            return Ok(GrantAdmin::AlreadyAdmin);
        }
        let now = time::OffsetDateTime::now_utc();
        // Spec section 25: no staff role for a suspended account, from the operator neither.
        if suspensions::is_active(&mut tx, user.id, now).await? {
            return Err(AppError::Conflict(
                "the account is suspended: an Admin lifts the suspension first".to_owned(),
            ));
        }
        users::set_role_admin(&mut tx, user.id).await?;
        // FR-04.5: the history shows the change with no Admin: the operator made it (§6.2).
        role_changes::insert(&mut tx, user.id, user.role(), Role::Admin, None, now).await?;
        tx.commit().await?;
        tracing::info!(user = %user.id, "Admin role granted by the operator");
        Ok(GrantAdmin::Granted)
    }
}
