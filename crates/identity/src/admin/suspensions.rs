//! Suspending and lifting from the admin panel (FR-04.4, UC-04.2). Moderators suspend from the
//! moderation queue only (FR-15.7, `IdentityService::suspend`); nothing here is theirs.

use kernel::{Actor, AppError, Role, UserId};
use time::OffsetDateTime;

use super::{AdminService, require_admin};
use crate::domain::parse_suspension_reason;
use crate::store::{
    suspensions::{self, Origin},
    users,
};

impl AdminService {
    /// Suspends `user` directly, with a reason and an optional end (`None`: until lifted). The
    /// rules of `IdentityService::suspend` apply (oneself and staff `Forbidden`, reason 1–1000
    /// characters and an end ahead `Validation`, an active suspension `Conflict`, unknown or
    /// unverified `NotFound`); the history records it as given from the admin panel. 60
    /// suspensions and lifts per hour per Admin.
    pub async fn suspend(
        &self,
        actor: &Actor,
        user: UserId,
        reason: &str,
        ends_at: Option<OffsetDateTime>,
    ) -> Result<(), AppError> {
        require_admin(actor)?;
        self.suspension_limit.check(&actor.id.0.to_string())?;
        self.identity
            .suspend_from(actor, user, reason, ends_at, Origin::AdminPanel)
            .await
    }

    /// Lifts `user`'s active suspension (UC-04.2 A1): they can use Solaris again from their
    /// next request. `reason` follows the suspension reason's rule (1–1000 characters after
    /// surrounding spaces, else `Validation`) and is kept for the user's history (W-ADMIN-06).
    /// `Conflict` when there is none (never suspended, already lifted, or ended by itself);
    /// unknown or unverified `NotFound`. The Admin's and the user's rows are locked first and
    /// the Admin's role read again (a demoted Admin lifts nothing); the lifting Admin's name is
    /// kept (ADR 0020). Nothing is published: every request reads the suspension again, and the
    /// kernel has no event for a lift (ADR 0016).
    pub async fn lift_suspension(
        &self,
        actor: &Actor,
        user: UserId,
        reason: &str,
    ) -> Result<(), AppError> {
        require_admin(actor)?;
        self.suspension_limit.check(&actor.id.0.to_string())?;
        let reason = parse_suspension_reason(reason)?;
        let now = self.now();
        let mut tx = self.db().begin().await?;
        let rows = users::lock_many_for_update(&mut tx, &[actor.id.0, user.0]).await?;
        let admin = rows
            .iter()
            .find(|row| row.id == actor.id.0 && row.role() == Role::Admin)
            .ok_or(AppError::Forbidden)?;
        rows.iter()
            .find(|row| row.id == user.0 && row.verified)
            .ok_or(AppError::NotFound)?;
        if !suspensions::lift(&mut tx, user.0, actor.id.0, &admin.username, reason, now).await? {
            return Err(AppError::Conflict("this user is not suspended".to_owned()));
        }
        tx.commit().await?;
        tracing::info!(user = %user.0, by = %actor.id.0, "suspension lifted");
        Ok(())
    }
}
