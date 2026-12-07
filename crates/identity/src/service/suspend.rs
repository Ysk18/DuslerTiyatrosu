//! Suspending a user (FR-02.10, FR-04.4, FR-15.7). Moderation calls [`IdentityService::suspend`]
//! from a queue item (#124); the admin panel suspends through `AdminService::suspend` (the same
//! rules, recorded as given from the panel). Lifting is the admin panel's (`AdminService`).

use kernel::{Actor, AppError, DomainEvent, Role, UserId};
use time::OffsetDateTime;

use super::IdentityService;
use crate::{
    domain::{check_suspension_end, parse_suspension_reason},
    store::{
        suspensions::{self, Origin},
        users,
    },
};

impl IdentityService {
    /// Suspends `user` from now until `ends_at` (`None`: until an Admin lifts it).
    ///
    /// - `by` needs `Moderator` or higher. A Moderator gives an end at most 30 days ahead; only
    ///   an Admin goes further or leaves it open. Otherwise `Forbidden`.
    /// - `reason`: 1–1000 characters after surrounding spaces; the end must lie ahead
    ///   (`Validation`).
    /// - Staff targets are refused for every caller, and so is oneself (`Forbidden`): an Admin
    ///   demotes a Moderator first. An unknown or unverified user is `NotFound`, as for the
    ///   policy (spec §29).
    /// - An active suspension stays as it is: `Conflict`.
    ///
    /// The suspender's and the target's `users` rows are locked first, so a concurrent
    /// promotion cannot end with a suspended Moderator, and the suspender's role is read again
    /// under the lock (a demotion a moment ago counts). No session is deleted: every request and refresh checks the
    /// suspension and answers `account_suspended`. `UserSuspended` is published after the
    /// commit (realtime closes the user's sockets). The suspender's name and role are kept
    /// (ADR 0020), and the history shows it as given from the moderation queue.
    pub async fn suspend(
        &self,
        by: &Actor,
        user: UserId,
        reason: &str,
        ends_at: Option<OffsetDateTime>,
    ) -> Result<(), AppError> {
        self.suspend_from(by, user, reason, ends_at, Origin::ModerationQueue)
            .await
    }

    /// [`Self::suspend`], recording where it was given. The admin panel needs `Admin`. An
    /// unverified account is `NotFound`, as for the policy.
    pub(crate) async fn suspend_from(
        &self,
        by: &Actor,
        user: UserId,
        reason: &str,
        ends_at: Option<OffsetDateTime>,
        origin: Origin,
    ) -> Result<(), AppError> {
        let required = match origin {
            Origin::ModerationQueue => Role::Moderator,
            Origin::AdminPanel => Role::Admin,
        };
        by.require(required)?;
        let reason = parse_suspension_reason(reason)?;
        let now = self.now();
        check_suspension_end(by.role, now, ends_at)?;
        if user == by.id {
            return Err(AppError::Forbidden);
        }

        let mut tx = self.inner.db.begin().await?;
        // The decider's row is locked with the target's (id order, like a role change) and
        // their role read again: an `Actor` resolved before a demotion decides nothing.
        let rows = users::lock_many_for_update(&mut tx, &[by.id.0, user.0]).await?;
        let decider = rows
            .iter()
            .find(|row| row.id == by.id.0 && row.role() >= required)
            .ok_or(AppError::Forbidden)?;
        check_suspension_end(decider.role(), now, ends_at)?;
        let target = rows
            .iter()
            .find(|row| row.id == user.0 && row.verified)
            .ok_or(AppError::NotFound)?;
        if target.role() != Role::User {
            return Err(AppError::Forbidden);
        }
        if suspensions::is_active(&mut tx, user.0, now).await? {
            return Err(AppError::Conflict(
                "this user is already suspended".to_owned(),
            ));
        }
        suspensions::insert(
            &mut tx,
            suspensions::NewSuspension {
                user: user.0,
                reason,
                by: by.id.0,
                by_name: Some(&decider.username),
                by_role: decider.role(),
                origin,
                starts_at: now,
                ends_at,
            },
        )
        .await?;
        tx.commit().await?;
        self.inner
            .events
            .publish(DomainEvent::UserSuspended { user });
        Ok(())
    }
}
