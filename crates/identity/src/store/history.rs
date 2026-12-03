//! A user's history for the admin panel (FR-04.5): `role_changes` and `suspensions` (given and
//! lifted) in one list, newest first.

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
}

/// Entries of `user`, newest first (ties: the later id, then a lift before its suspension).
/// Role changes and lifts are made by Admins only, so their decider's role is `admin`.
pub(crate) async fn of_user(
    conn: &mut PgConnection,
    user: Uuid,
    offset: i64,
    limit: i64,
) -> Result<Vec<HistoryRow>, sqlx::Error> {
    sqlx::query_as(
        "SELECT kind, at, by_id, by_name, by_role, old_role, new_role, reason, ends_at, origin
           FROM (
                SELECT id, 'role_changed' AS kind, changed_at AS at, changed_by AS by_id,
                       changed_by_name AS by_name,
                       CASE WHEN changed_by_name IS NULL THEN NULL ELSE 'admin' END AS by_role,
                       old_role::text AS old_role, new_role::text AS new_role,
                       NULL::text AS reason, NULL::timestamptz AS ends_at, NULL::text AS origin
                  FROM identity.role_changes WHERE user_id = $1
                UNION ALL
                SELECT id, 'suspended', starts_at, suspended_by, suspended_by_name,
                       suspended_by_role::text, NULL, NULL, reason, ends_at, origin
                  FROM identity.suspensions WHERE user_id = $1
                UNION ALL
                SELECT id, 'suspension_lifted', lifted_at, lifted_by, lifted_by_name,
                       CASE WHEN lifted_by_name IS NULL THEN NULL ELSE 'admin' END,
                       NULL, NULL, lift_reason, NULL, NULL
                  FROM identity.suspensions WHERE user_id = $1 AND lifted_at IS NOT NULL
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
