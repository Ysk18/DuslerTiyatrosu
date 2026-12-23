//! Steps other areas run inside account deletion (ADR 0023, amending ADR 0020).
//!
//! Most areas need nothing: their rows go with the `identity.users` row through
//! `ON DELETE CASCADE` or keep a name snapshot with `SET NULL`. A step is for a rule a foreign
//! key cannot express, such as chat's room ownership hand-over (FR-11.7). Areas above
//! `identity` implement [`AccountDeletionStep`]; `services/api/src/state.rs` registers each
//! one with [`crate::IdentityService::with_deletion_step`], like `RelationshipLookup`.

use std::{future::Future, pin::Pin};

use async_trait::async_trait;
use kernel::{AppError, UserId};
use sqlx::PgConnection;

/// One area's part of deleting an account.
///
/// `before_delete` runs on the deletion's own connection, inside its transaction, after the
/// user row is locked and the confirmation passed, and before `DELETE FROM identity.users`.
/// It still sees all of the user's rows, and its writes commit or roll back with the
/// deletion. Rules:
///
/// - Write only your own schema, through your own store, and lock rows in a fixed order
///   (the user row is already locked `FOR UPDATE`).
/// - Publish nothing here: return the frames and events as [`AfterCommit`] work, which runs
///   only once the deletion committed.
/// - An error rolls back the whole deletion (the user gets `500` and can try again). Identity
///   logs only [`Self::name`], never the error, so put any detail you need into your own log
///   line, without personal data.
#[async_trait]
pub trait AccountDeletionStep: Send + Sync {
    /// A short name for the log, such as `"chat"`.
    fn name(&self) -> &'static str;

    async fn before_delete(
        &self,
        conn: &mut PgConnection,
        user: UserId,
    ) -> Result<AfterCommit, AppError>;
}

/// Work that must wait until the deletion committed: frames, events. Futures are lazy, so
/// nothing in it runs before identity awaits it after the commit; when the deletion rolls
/// back, it is dropped without running.
///
/// It runs after the commit and before the `204`, in a task of its own, so a dropped request
/// cannot skip it (SEC-CHAT-14). Keep it short and infallible (publishing to the bus and the
/// hub), and do not wait on the database or the network in it: the user waits for it, and a
/// panic would hit a deletion that already happened.
#[must_use = "return it from the step; identity runs it after the commit"]
pub struct AfterCommit(Option<Pin<Box<dyn Future<Output = ()> + Send + 'static>>>);

impl AfterCommit {
    /// No work after the commit.
    pub fn nothing() -> Self {
        Self(None)
    }

    pub fn new(work: impl Future<Output = ()> + Send + 'static) -> Self {
        Self(Some(Box::pin(work)))
    }

    pub(crate) async fn run(self) {
        if let Some(work) = self.0 {
            work.await;
        }
    }
}
