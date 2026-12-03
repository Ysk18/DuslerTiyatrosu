//! Changing a user's role (FR-04.3, UC-04.1), recorded in `role_changes` (FR-04.5).

use kernel::{Actor, AppError, Role, UserId};

use super::{AdminService, require_admin};
use crate::store::{role_changes, suspensions, users};

/// What a role change did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoleChange {
    Changed,
    /// The user already had the role: nothing was written.
    Unchanged,
}

impl AdminService {
    /// Gives `user` the role `role`. It applies from the user's next request, because every
    /// request reads the role (SEC-02).
    ///
    /// - Admins only; one's own role is `Forbidden` (UC-04.1 E1), so an Admin always remains.
    /// - The Admin's and the target's rows are locked together, and the Admin's role is read
    ///   again under the lock: two Admins demoting each other at once cannot both succeed.
    /// - Unknown or unverified user: `NotFound`. The same role: `Unchanged`, no audit row.
    /// - Staff roles for a suspended user: `Conflict` (`suspend` never makes a suspended
    ///   Moderator; lift first).
    /// - 30 per hour per Admin (`RateLimited`), refused ones included.
    pub async fn change_role(
        &self,
        actor: &Actor,
        user: UserId,
        role: Role,
    ) -> Result<RoleChange, AppError> {
        require_admin(actor)?;
        self.role_limit.check(&actor.id.0.to_string())?;
        if user == actor.id {
            return Err(AppError::Forbidden);
        }
        let now = self.now();

        let mut tx = self.db().begin().await?;
        let rows = users::lock_many_for_update(&mut tx, &[actor.id.0, user.0]).await?;
        let admin = rows
            .iter()
            .find(|row| row.id == actor.id.0 && row.role() == Role::Admin)
            .ok_or(AppError::Forbidden)?;
        let target = rows
            .iter()
            .find(|row| row.id == user.0 && row.verified)
            .ok_or(AppError::NotFound)?;
        let old = target.role();
        if old == role {
            return Ok(RoleChange::Unchanged);
        }
        if role > Role::User && suspensions::is_active(&mut tx, user.0, now).await? {
            return Err(AppError::Conflict(
                "the user is suspended: lift the suspension first".to_owned(),
            ));
        }
        users::set_role(&mut tx, user.0, role, now).await?;
        role_changes::insert(
            &mut tx,
            user.0,
            old,
            role,
            Some((admin.id, &admin.username)),
            now,
        )
        .await?;
        tx.commit().await?;
        tracing::info!(user = %user.0, by = %actor.id.0, ?role, "role changed");
        Ok(RoleChange::Changed)
    }
}
