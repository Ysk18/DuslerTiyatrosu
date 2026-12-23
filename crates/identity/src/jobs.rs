//! The hourly clean-up (identity auth spec §5, §6). `services/api` schedules it.

use kernel::AppError;
use time::Duration;

use crate::{
    IdentityService,
    store::{email_tokens, sessions, tombstones, users},
    tombstone::held_since,
};

/// Accounts not verified within this time are deleted, freeing e-mail and username (SEC-32).
const UNVERIFIED_ACCOUNT_LIFETIME: Duration = Duration::days(7);
/// Revoked sessions are kept this long for support questions, then deleted.
const REVOKED_SESSION_RETENTION: Duration = Duration::days(30);

/// What one run removed (logged as counts only).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct CleanupReport {
    pub sessions: u64,
    pub refresh_tokens: u64,
    pub email_tokens: u64,
    pub unverified_accounts: u64,
    /// Tombstones of deletions more than 30 days ago (SR-29): their e-mail and username are free.
    pub tombstones: u64,
    /// Expired WebSocket tickets and hand-off codes.
    pub codes: usize,
}

/// Deletes expired sessions and tokens, stale unverified accounts and the tombstones of deletions
/// more than 30 days ago, sweeps the in-memory codes and forgets idle rate-limit keys. Used
/// refresh tokens stay until they expire: they are what detects a replayed token (spec §7.2).
pub async fn cleanup(service: &IdentityService) -> Result<CleanupReport, AppError> {
    let now = service.now();
    let mut conn = service.inner.db.acquire().await?;
    let sessions = sessions::delete_ended(&mut conn, now, now - REVOKED_SESSION_RETENTION).await?;
    let refresh_tokens = sessions::delete_expired_refresh_tokens(&mut conn, now).await?;
    let email_tokens = email_tokens::delete_spent(&mut conn, now).await?;
    let unverified_accounts =
        users::delete_unverified_created_before(&mut conn, now - UNVERIFIED_ACCOUNT_LIFETIME)
            .await?;
    let tombstones = tombstones::delete_made_before(&mut conn, held_since(now)).await?;
    drop(conn);
    let codes = service.sweep_ws_tickets();
    service.limits().retain_recent();

    Ok(CleanupReport {
        sessions,
        refresh_tokens,
        email_tokens,
        unverified_accounts,
        tombstones,
        codes,
    })
}
