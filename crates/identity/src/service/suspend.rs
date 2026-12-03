//! Suspending a user (FR-02.10, FR-04.4, FR-15.7). Moderation (from a queue item, #124) and
//! admin-api (directly) call it; the routes are theirs. Lifting and changing a suspension
//! belong to admin-api.

use kernel::{Actor, AppError, DomainEvent, Role, UserId};
use time::OffsetDateTime;

use super::IdentityService;
use crate::{
    domain::{check_suspension_end, parse_suspension_reason},
    store::{suspensions, users},
};

impl IdentityService {
    /// Suspends `user` from now until `ends_at` (`None`: until an Admin lifts it).
    ///
    /// - `by` needs `Moderator` or higher. A Moderator gives an end at most 30 days ahead; only
    ///   an Admin goes further or leaves it open. Otherwise `Forbidden`.
    /// - `reason`: 1–1000 characters after surrounding spaces; the end must lie ahead
    ///   (`Validation`).
    /// - Staff targets are refused for every caller, and so is oneself (`Forbidden`): an Admin
    ///   demotes a Moderator first. An unknown user is `NotFound`.
    /// - An active suspension stays as it is: `Conflict`.
    ///
    /// The target's `users` row is locked first, so a concurrent promotion cannot end with a
    /// suspended Moderator. No session is deleted: every request and refresh checks the
    /// suspension and answers `account_suspended`. `UserSuspended` is published after the
    /// commit (realtime closes the user's sockets). The suspender's name is kept (ADR 0020).
    pub async fn suspend(
        &self,
        by: &Actor,
        user: UserId,
        reason: &str,
        ends_at: Option<OffsetDateTime>,
    ) -> Result<(), AppError> {
        by.require(Role::Moderator)?;
        let reason = parse_suspension_reason(reason)?;
        let now = self.now();
        check_suspension_end(by.role, now, ends_at)?;
        if user == by.id {
            return Err(AppError::Forbidden);
        }

        let mut tx = self.inner.db.begin().await?;
        match users::lock_for_update(&mut tx, user.0).await? {
            None => return Err(AppError::NotFound),
            Some(Role::User) => {}
            Some(Role::Moderator | Role::Admin) => return Err(AppError::Forbidden),
        }
        if suspensions::is_active(&mut tx, user.0, now).await? {
            return Err(AppError::Conflict(
                "this user is already suspended".to_owned(),
            ));
        }
        let by_name = users::usernames(&mut tx, &[by.id.0])
            .await?
            .into_iter()
            .next()
            .map(|(_, name)| name);
        suspensions::insert(
            &mut tx,
            user.0,
            reason,
            by.id.0,
            by_name.as_deref(),
            now,
            ends_at,
        )
        .await?;
        tx.commit().await?;
        self.inner
            .events
            .publish(DomainEvent::UserSuspended { user });
        Ok(())
    }
}
