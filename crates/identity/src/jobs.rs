//! The hourly clean-up (identity auth spec §5, §6). `services/api` schedules it.

use kernel::AppError;
use time::Duration;

use crate::IdentityService;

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
    /// Expired WebSocket tickets and hand-off codes.
    pub codes: usize,
}

/// Deletes expired sessions and tokens and stale unverified accounts, sweeps the in-memory codes
/// and forgets idle rate-limit keys. Used refresh tokens stay until they expire: they are what
/// detects a replayed token (spec §7.2).
pub async fn cleanup(service: &IdentityService) -> Result<CleanupReport, AppError> {
    let now = service.now();
    let db = &service.inner.db;
    let sessions = sqlx::query(
        "DELETE FROM identity.sessions
          WHERE expires_at <= $1 OR (revoked_at IS NOT NULL AND revoked_at <= $2)",
    )
    .bind(now)
    .bind(now - REVOKED_SESSION_RETENTION)
    .execute(db)
    .await?
    .rows_affected();
    let refresh_tokens = sqlx::query("DELETE FROM identity.refresh_tokens WHERE expires_at <= $1")
        .bind(now)
        .execute(db)
        .await?
        .rows_affected();
    let email_tokens = sqlx::query(
        "DELETE FROM identity.email_tokens WHERE expires_at <= $1 OR used_at IS NOT NULL",
    )
    .bind(now)
    .execute(db)
    .await?
    .rows_affected();
    let unverified_accounts = sqlx::query(
        "DELETE FROM identity.users WHERE email_verified_at IS NULL AND created_at <= $1",
    )
    .bind(now - UNVERIFIED_ACCOUNT_LIFETIME)
    .execute(db)
    .await?
    .rows_affected();
    let codes = service.sweep_ws_tickets();
    service.limits().retain_recent();

    Ok(CleanupReport {
        sessions,
        refresh_tokens,
        email_tokens,
        unverified_accounts,
        codes,
    })
}
