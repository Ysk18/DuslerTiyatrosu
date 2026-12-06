//! A user's history for the admin panel (FR-04.5): `role_changes`, `suspensions` (given and
//! lifted) and verification decisions (approved, rejected, revoked) in one list, newest first.

use sqlx::PgConnection;
use time::OffsetDateTime;
use uuid::Uuid;

/// One entry; the columns a kind does not have are `NULL`.
#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct HistoryRow {
    pub(crate) kind: String,
    pub(crate) at: OffsetDateTime,
    pub(crate) by_id: Option<Uuid>,
    pub(crate) by_name: Option<String>,
    pub(crate) by_role: Option<String>,
    pub(crate) old_role: Option<String>,
    pub(crate) new_role: Option<String>,
    pub(crate) reason: Option<String>,
    pub(crate) ends_at: Option<OffsetDateTime>,
    pub(crate) origin: Option<String>,
    /// The application's account type, on verification entries.
    pub(crate) account_type: Option<String>,
}

/// Entries of `user`, newest first (ties: the later id, then a lift before its suspension).
/// Role changes, lifts and verification decisions are made by Admins only, so their decider's
/// role is `admin`.
pub(crate) async fn of_user(
    conn: &mut PgConnection,
    user: Uuid,
    offset: i64,
    limit: i64,
) -> Result<Vec<HistoryRow>, sqlx::Error> {
    sqlx::query_as(
        "SELECT kind, at, by_id, by_name, by_role, old_role, new_role, reason, ends_at, origin,
                account_type
           FROM (
                SELECT id, 'role_changed' AS kind, changed_at AS at, changed_by AS by_id,
                       changed_by_name AS by_name,
                       CASE WHEN changed_by_name IS NULL THEN NULL ELSE 'admin' END AS by_role,
                       old_role::text AS old_role, new_role::text AS new_role,
                       NULL::text AS reason, NULL::timestamptz AS ends_at, NULL::text AS origin,
                       NULL::text AS account_type
                  FROM identity.role_changes WHERE user_id = $1
                UNION ALL
                SELECT id, 'suspended', starts_at, suspended_by, suspended_by_name,
                       suspended_by_role::text, NULL, NULL, reason, ends_at, origin, NULL
                  FROM identity.suspensions WHERE user_id = $1
                UNION ALL
                SELECT id, 'suspension_lifted', lifted_at, lifted_by, lifted_by_name,
                       CASE WHEN lifted_by_name IS NULL THEN NULL ELSE 'admin' END,
                       NULL, NULL, lift_reason, NULL, NULL, NULL
                  FROM identity.suspensions WHERE user_id = $1 AND lifted_at IS NOT NULL
                UNION ALL
                SELECT id, 'verification_' || status, decided_at, decided_by, decided_by_name,
                       'admin', NULL, NULL, rejection_reason, NULL, NULL, account_type
                  FROM identity.verification_requests
                 WHERE user_id = $1 AND status IN ('approved', 'rejected')
                UNION ALL
                SELECT id, 'verification_revoked', revoked_at, revoked_by, revoked_by_name,
                       'admin', NULL, NULL, revocation_reason, NULL, NULL, account_type
                  FROM identity.verification_requests
                 WHERE user_id = $1 AND revoked_at IS NOT NULL
           ) entries
          ORDER BY at DESC, id DESC, kind DESC
         OFFSET $2 LIMIT $3",
    )
    .bind(user)
    .bind(offset)
    .bind(limit)
    .fetch_all(conn)
    .await
}
