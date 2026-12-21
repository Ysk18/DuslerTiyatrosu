//! Account deletion (identity auth spec §6.1, FR-01.19, ADR 0020, ADR 0023).

use kernel::{Actor, AppError, Role};
use sqlx::PgConnection;

use super::IdentityService;
use crate::{
    password::verify_password,
    rate_limit::Rule,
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
    /// days (a tombstone of their hashes, SR-29, ADR 0036). Order: limit → Admin (`Conflict`) → confirmation
    /// (`Validation`) → in one transaction: lock the user row, every registered deletion step
    /// (ADR 0023), delete. A failing step rolls everything back (`Internal`, logged with the
    /// step's name only). After commit: `SessionsRevoked`, then the steps' after-commit work.
    /// An account that is already gone (a concurrent delete of the same user won) is `Ok`:
    /// what the caller asked for holds.
    pub async fn delete_account(
        &self,
        actor: &Actor,
        input: DeleteAccountInput,
    ) -> Result<(), AppError> {
        self.inner
            .limits
            .check(Rule::AccountDeletePerUser, &actor.id.to_string())?;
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
                self.confirm_with_google(user.id, input.google_id_token.as_deref())
                    .await?;
            }
        }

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
        // the time are kept.
        let hasher = self.tombstone_hasher();
        tombstones::insert(
            &mut tx,
            &hasher.email(&user.email),
            &hasher.username(&user.username),
            self.now(),
        )
        .await?;
        // The statement itself refuses Admins too (defence in depth; the row lock above already
        // stops a promotion racing this request).
        if !users::delete_unless_admin(&mut tx, user.id).await? {
            return Err(AppError::Conflict(ADMIN_REFUSED.to_owned()));
        }
        tx.commit().await?;

        tracing::info!(user = %actor.id, "account deleted");
        if !live.is_empty() {
            self.publish_revoked(actor.id, live);
        }
        for work in after_commit {
            work.run().await;
        }
        Ok(())
    }
}
