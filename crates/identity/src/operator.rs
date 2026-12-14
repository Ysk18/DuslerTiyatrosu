//! Operator tasks run on the server, never reachable from HTTP (identity auth spec §6.2).

use kernel::{AppError, Role, UserId};
use sqlx::{PgConnection, PgPool};

use crate::{
    domain::{check_password, parse_email, parse_username},
    password::hash_password,
    store::{role_changes, sessions, suspensions, users},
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
        // Spec section 29: no staff role for a suspended account, from the operator neither.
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

    /// The id and username of the Admin with `email`, for operator tasks that record who
    /// decided (the staging demo seed, WBS-17.4). `NotFound` when no account has the address or
    /// it is not an Admin.
    pub async fn admin_by_email(&self, email: &str) -> Result<(UserId, String), AppError> {
        let email = parse_email(email)?;
        let mut conn = self.db.acquire().await?;
        let user = users::find_by_email(&mut conn, email.as_str(), false)
            .await?
            .filter(|user| user.role() == Role::Admin)
            .ok_or(AppError::NotFound)?;
        Ok((UserId(user.id), user.username))
    }

    /// `password` hashed as account passwords are, after the same strength check a user's own
    /// password gets (checked against a demo account's e-mail and username). For the staging
    /// demo accounts (WBS-17.4), whose password the operator chooses; never logged.
    pub async fn demo_password_hash(&self, password: &str) -> Result<String, AppError> {
        check_password(
            password,
            &parse_email("demo@solaris.test")?,
            &parse_username("demo")?,
        )?;
        hash_password(password.to_owned()).await
    }

    /// Gives the demo accounts `users` the password behind `password_hash` (from
    /// [`Self::demo_password_hash`]) and ends their sessions, inside the caller's transaction, so
    /// a new password also locks out whoever logged in with a leaked one. A demo account promoted
    /// on staging gets the password too (a leaked password must stay rotatable); such accounts
    /// are named in [`DemoPasswords::staff`] so the operator can demote them.
    pub async fn set_demo_passwords(
        conn: &mut PgConnection,
        users: &[UserId],
        password_hash: &str,
    ) -> Result<DemoPasswords, AppError> {
        let ids: Vec<uuid::Uuid> = users.iter().map(|user| user.0).collect();
        let now = time::OffsetDateTime::now_utc();
        let changed = users::set_demo_password_hash(&mut *conn, &ids, password_hash, now).await?;
        for id in &ids {
            sessions::revoke_all(&mut *conn, *id, "operator_password_reset", now, None).await?;
        }
        let staff = users::staff_usernames(&mut *conn, &ids).await?;
        Ok(DemoPasswords { changed, staff })
    }
}

/// What [`Operator::set_demo_passwords`] did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DemoPasswords {
    /// How many accounts got the password.
    pub changed: u64,
    /// Usernames of the demo accounts that hold a staff role (Moderator or Admin), sorted.
    pub staff: Vec<String>,
}
