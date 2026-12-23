//! Moderation's step of account deletion (ADR 0023; #424 review, SR-22). The link index keeps a
//! deleted account's rows with a `NULL` author only for Movie Nights and Film Events, which stay
//! in their room and stay moderated. Every other row (a profile, a review, a list, a message)
//! goes with the account, as the cascade did before, so no user id or linked site outlives it
//! (ADR 0020). Pool-free: it works on the deletion's own connection.

use async_trait::async_trait;
use identity::{AccountDeletionStep, AfterCommit};
use kernel::{AppError, UserId};
use sqlx::PgConnection;

use crate::store;

/// Registered with `IdentityService::with_deletion_step` in `services/api/src/state.rs`.
#[derive(Clone, Default)]
pub struct AccountDeletion;

impl AccountDeletion {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl AccountDeletionStep for AccountDeletion {
    fn name(&self) -> &'static str {
        "moderation"
    }

    async fn before_delete(
        &self,
        conn: &mut PgConnection,
        user: UserId,
    ) -> Result<AfterCommit, AppError> {
        store::forget_links_of(conn, user.0).await.inspect_err(
            |error| tracing::warn!(%error, "moderation account deletion step failed"),
        )?;
        Ok(AfterCommit::nothing())
    }
}
