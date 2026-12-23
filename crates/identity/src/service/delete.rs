//! Account deletion (identity auth spec §6.1, FR-01.19, ADR 0020, ADR 0023).

use kernel::{Actor, AppError, Role, UserId};
use sqlx::{PgConnection, Postgres, Transaction};
use uuid::Uuid;

use super::{IdentityService, confirm::Confirmation};
use crate::{
    deletion_steps::AfterCommit,
    store::{sessions, tombstones, users},
    tombstone::{TombstoneHasher, held_since},
};

/// How the user confirms: the password, or for an account without one (Google-only) a fresh
/// Google ID token of its linked Google account (spec §6.1).
#[derive(Debug, Default)]
pub struct DeleteAccountInput {
    pub password: Option<String>,
    pub google_id_token: Option<String>,
}

const ADMIN_REFUSED: &str =
    "an Admin account cannot be deleted; another Admin must remove the role first";

impl IdentityService {
    /// The hashes of the deletion cooling-off (SR-29, ADR 0036).
    pub(crate) fn tombstone_hasher(&self) -> TombstoneHasher {
        TombstoneHasher::new(&self.inner.config.jwt_secret)
    }

    /// Whether an account deleted in the last 30 days had `username` (any case; SR-29).
    pub(crate) async fn username_held(
        &self,
        conn: &mut PgConnection,
        username: &str,
    ) -> Result<bool, sqlx::Error> {
        let hash = self.tombstone_hasher().username(username);
        Ok(
            !tombstones::usernames_held(conn, &[hash], held_since(self.now()))
                .await?
                .is_empty(),
        )
    }

    /// Deletes the caller's account at once: the `users` row goes, and the database removes
    /// their data in every area. Its e-mail address and username cannot be taken again for 30
    /// days (a tombstone of their hashes, SR-29, ADR 0036). Order: Admin (`Conflict`) →
    /// confirmation (`Validation`; five wrong per 15 minutes per session, 50 an hour per user,
    /// then `RateLimited`: `confirm_credential`, SR-01) → in one transaction: lock the user
    /// row, every registered deletion step (ADR 0023), delete. A failing step rolls everything
    /// back (`Internal`, logged with the step's name only). After commit, even when the request
    /// is dropped: `SessionsRevoked`, then the steps' after-commit work.
    /// An account that is already gone (a concurrent delete of the same user won) is `Ok`:
    /// what the caller asked for holds.
    pub async fn delete_account(
        &self,
        actor: &Actor,
        input: DeleteAccountInput,
    ) -> Result<(), AppError> {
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
        let confirmation = Confirmation {
            password: input.password,
            google_id_token: input.google_id_token,
        };
        self.confirm_credential(actor, &user, confirmation).await?;

        let mut tx = self.inner.db.begin().await?;
        // The user row first (user → sessions → tokens, the order of every other writer), so a
        // racing refresh or login waits instead of deadlocking.
        match users::lock_for_update(&mut tx, user.id).await? {
            None => return Ok(()),
            Some(Role::Admin) => return Err(AppError::Conflict(ADMIN_REFUSED.to_owned())),
            Some(_) => {}
        }
        let live = sessions::live_sessions(&mut tx, user.id).await?;
        // Other areas' steps see the user and write in this transaction (ADR 0023). Dropping
        // `tx` on an error rolls their writes back with ours.
        let steps = self.deletion_steps();
        let mut after_commit = Vec::with_capacity(steps.len());
        for step in &steps {
            match step.before_delete(&mut tx, actor.id).await {
                Ok(work) => after_commit.push(work),
                Err(_) => {
                    // The step's error may carry personal data: log its name only.
                    tracing::error!(step = step.name(), "account deletion step failed");
                    return Err(AppError::internal("account deletion step failed"));
                }
            }
        }
        // The e-mail address and username wait 30 days (SR-29, ADR 0036): only their hashes and
        // the time are kept. Read again under the row lock: a rename or e-mail change that
        // committed since the first read must not leave the old value held and the new one free.
        let Some(locked) = users::find_by_id(&mut tx, user.id).await? else {
            return Ok(());
        };
        let hasher = self.tombstone_hasher();
        tombstones::insert(
            &mut tx,
            &hasher.email(&locked.email),
            &hasher.username(&locked.username),
            self.now(),
        )
        .await?;
        // The statement itself refuses Admins too (defence in depth; the row lock above already
        // stops a promotion racing this request).
        if !users::delete_unless_admin(&mut tx, user.id).await? {
            return Err(AppError::Conflict(ADMIN_REFUSED.to_owned()));
        }
        self.commit_deletion(tx, actor.id, live, after_commit).await
    }

    /// Commits the deletion, then closes the user's sockets and runs the steps' work. All of it
    /// runs in a task of its own, so a request dropped while Postgres applies the commit (the
    /// client went away, or the 30 s timeout) cannot delete the account and leave its sockets
    /// receiving rooms (SEC-CHAT-14). When the commit fails, the sockets close all the same: it
    /// may have been applied before its answer was lost, and a user who still has the account
    /// only logs in again. The steps' work tells others that the user left, so it does not run.
    async fn commit_deletion(
        &self,
        tx: Transaction<'static, Postgres>,
        user: UserId,
        live: Vec<Uuid>,
        after_commit: Vec<AfterCommit>,
    ) -> Result<(), AppError> {
        let service = self.clone();
        let task = tokio::spawn(async move {
            let committed = tx.commit().await;
            if !live.is_empty() {
                service.publish_revoked(user, live);
            }
            committed?;
            tracing::info!(%user, "account deleted");
            for work in after_commit {
                work.run().await;
            }
            Ok(())
        });
        task.await.map_err(|error| {
            AppError::internal(format!("the commit of a deletion stopped: {error}"))
        })?
    }
}
