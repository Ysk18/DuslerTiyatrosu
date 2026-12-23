//! Changing a user's role (FR-04.3, UC-04.1), recorded in `role_changes` (FR-04.5), confirmed
//! with the acting Admin's password and told to every Admin and the user (ADR 0037, SR-08).

use kernel::{Actor, AppError, Role, UserId};
use time::OffsetDateTime;

use super::{AdminService, require_admin};
use crate::{
    Confirmation,
    mail::role_changed_mail,
    store::{admin_users, role_changes, suspensions, users},
};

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
    /// - Confirmed in the same request, like account deletion (ADR 0037): the Admin's password,
    ///   or for an Admin without one a fresh ID token of their own Google account. Missing or
    ///   wrong: `Validation`, before anything about the target is read; wrong ones count like
    ///   deletion's, 5 in 15 minutes per session and 50 an hour per Admin, then `RateLimited` (a
    ///   correct one does not count; SR-01, ADR 0038).
    /// - The Admin's and the target's rows are locked together, and the Admin's role is read
    ///   again under the lock: two Admins demoting each other at once cannot both succeed.
    /// - Unknown or unverified user: `NotFound`. The same role: `Unchanged`, no audit row.
    /// - Staff roles for a suspended user: `Conflict` (`suspend` never makes a suspended
    ///   Moderator; lift first).
    /// - 10 per hour per Admin (`RateLimited`), refused ones included.
    /// - After the commit, every Admin and the user get the notice E-06; nothing is sent when
    ///   nothing changed.
    pub async fn change_role(
        &self,
        actor: &Actor,
        user: UserId,
        role: Role,
        confirmation: Confirmation,
    ) -> Result<RoleChange, AppError> {
        require_admin(actor)?;
        let key = actor.id.0.to_string();
        self.role_limit.check(&key)?;
        if user == actor.id {
            return Err(AppError::Forbidden);
        }
        let me = {
            let mut conn = self.db().acquire().await?;
            users::find_by_id(&mut conn, actor.id.0).await?
        }
        .ok_or(AppError::Forbidden)?;
        // Counted before the check, so parallel guesses cannot all slip under the limit; given
        // back once the confirmation is right (only failures count).
        self.identity
            .confirm_credential(actor, &me, confirmation)
            .await?;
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
        let notice = Notice {
            user,
            target: target.username.clone(),
            old,
            new: role,
            admin: admin.username.clone(),
            at: now,
        };
        self.send_role_notices(notice).await;
        Ok(RoleChange::Changed)
    }

    /// E-06 to every Admin and the user, after the commit. A failed read or send is logged and
    /// never undoes the change (NFR-37, as for E-05).
    async fn send_role_notices(&self, notice: Notice) {
        let recipients = match self.db().acquire().await {
            Ok(mut conn) => admin_users::role_change_recipients(&mut conn, notice.user.0).await,
            Err(error) => Err(error),
        };
        let Ok(recipients) = recipients else {
            tracing::warn!("role change notices not sent: recipients could not be read");
            return;
        };
        for (email, username) in recipients {
            self.identity
                .send_mail(role_changed_mail(
                    &email,
                    &username,
                    &notice.target,
                    role_label(notice.old),
                    role_label(notice.new),
                    &notice.admin,
                    notice.at,
                ))
                .await;
        }
    }
}

/// What E-06 says.
struct Notice {
    user: UserId,
    target: String,
    old: Role,
    new: Role,
    admin: String,
    at: OffsetDateTime,
}

/// The role as the e-mail names it.
fn role_label(role: Role) -> &'static str {
    match role {
        Role::User => "User",
        Role::Moderator => "Moderator",
        Role::Admin => "Admin",
    }
}
