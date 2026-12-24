//! The admin panel's reads of `identity.users` with each user's active suspension (FR-04.2).
//! The `verified` filter reads `identity.verification_requests` with the rule of
//! `verification::store::verified_among` (V1: approved and not revoked).

use sqlx::PgConnection;
use time::OffsetDateTime;
use uuid::Uuid;

/// One user row with their active suspension, if any.
#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct AdminUserRow {
    pub(crate) id: Uuid,
    pub(crate) username: String,
    pub(crate) email: String,
    pub(crate) role: String,
    pub(crate) created_at: OffsetDateTime,
    pub(crate) suspended: bool,
    pub(crate) suspended_until: Option<OffsetDateTime>,
}

/// The filters of a list; `pattern` is a ready `ILIKE` pattern with `\` as the escape.
pub(crate) struct Filter<'a> {
    pub(crate) pattern: Option<&'a str>,
    pub(crate) role: Option<&'static str>,
    pub(crate) verified: Option<bool>,
    pub(crate) suspended: Option<bool>,
    pub(crate) now: OffsetDateTime,
}

/// Verified accounts with the active suspension of each (the one ending last), as a sub-query
/// the list, the count and the single read share. `$1` is now.
const USERS: &str = "
    SELECT u.id, u.username::text AS username, u.email::text AS email, u.role::text AS role,
           u.created_at, s.user_id IS NOT NULL AS suspended, s.ends_at AS suspended_until
      FROM identity.users u
      LEFT JOIN LATERAL (
            SELECT user_id, ends_at FROM identity.suspensions
             WHERE user_id = u.id AND lifted_at IS NULL AND starts_at <= $1
               AND (ends_at IS NULL OR ends_at > $1)
             ORDER BY ends_at DESC NULLS FIRST LIMIT 1) s ON true
     WHERE u.email_verified_at IS NOT NULL";

/// `$2` pattern, `$3` role, `$4` verified, `$5` suspended; each `NULL` for "any".
const FILTER: &str = "
       AND ($2::text IS NULL OR username ILIKE $2 ESCAPE '\\' OR email ILIKE $2 ESCAPE '\\')
       AND ($3::text IS NULL OR role = $3)
       AND ($5::bool IS NULL OR suspended = $5)
       AND ($4::bool IS NULL OR $4 = EXISTS (
            SELECT 1 FROM identity.verification_requests v
             WHERE v.user_id = users.id AND v.status = 'approved' AND v.revoked_at IS NULL))";

/// One page, newest (`oldest` false) or oldest first; ties by id.
pub(crate) async fn list(
    conn: &mut PgConnection,
    filter: &Filter<'_>,
    oldest: bool,
    offset: i64,
    limit: i64,
) -> Result<Vec<AdminUserRow>, sqlx::Error> {
    let order = if oldest {
        "created_at, id"
    } else {
        "created_at DESC, id DESC"
    };
    // Only constant fragments are formatted in; every value is a bind parameter.
    let sql = format!(
        "SELECT * FROM ({USERS}) users WHERE true {FILTER} ORDER BY {order} OFFSET $6 LIMIT $7"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(filter.now)
        .bind(filter.pattern)
        .bind(filter.role)
        .bind(filter.verified)
        .bind(filter.suspended)
        .bind(offset)
        .bind(limit)
        .fetch_all(conn)
        .await
}

/// How many users the filter matches.
pub(crate) async fn count(
    conn: &mut PgConnection,
    filter: &Filter<'_>,
) -> Result<i64, sqlx::Error> {
    let sql = format!("SELECT count(*) FROM ({USERS}) users WHERE true {FILTER}");
    sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .bind(filter.now)
        .bind(filter.pattern)
        .bind(filter.role)
        .bind(filter.verified)
        .bind(filter.suspended)
        .fetch_one(conn)
        .await
}

/// One verified account.
pub(crate) async fn get(
    conn: &mut PgConnection,
    id: Uuid,
    now: OffsetDateTime,
) -> Result<Option<AdminUserRow>, sqlx::Error> {
    let sql = format!("SELECT * FROM ({USERS}) users WHERE id = $2");
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(now)
        .bind(id)
        .fetch_optional(conn)
        .await
}

/// The active suspension of `user` with its decider (the one ending last).
#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct ActiveSuspensionRow {
    pub(crate) reason: String,
    pub(crate) starts_at: OffsetDateTime,
    pub(crate) ends_at: Option<OffsetDateTime>,
    pub(crate) origin: Option<String>,
    pub(crate) suspended_by: Option<Uuid>,
    pub(crate) suspended_by_name: Option<String>,
    pub(crate) suspended_by_role: Option<String>,
}

pub(crate) async fn active_suspension(
    conn: &mut PgConnection,
    user: Uuid,
    now: OffsetDateTime,
) -> Result<Option<ActiveSuspensionRow>, sqlx::Error> {
    sqlx::query_as(
        "SELECT reason, starts_at, ends_at, origin, suspended_by, suspended_by_name,
                suspended_by_role::text AS suspended_by_role
           FROM identity.suspensions
          WHERE user_id = $1 AND lifted_at IS NULL AND starts_at <= $2
            AND (ends_at IS NULL OR ends_at > $2)
          ORDER BY ends_at DESC NULLS FIRST LIMIT 1",
    )
    .bind(user)
    .bind(now)
    .fetch_optional(conn)
    .await
}

/// Who gets the notice of a role change (ADR 0037): every verified Admin and the user, once
/// each, as `(email, username)`. Read after the change committed, so a new Admin is listed once
/// and a demoted one only as the user.
pub(crate) async fn role_change_recipients(
    conn: &mut PgConnection,
    user: Uuid,
) -> Result<Vec<(String, String)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT email::text, username::text FROM identity.users
          WHERE id = $1 OR (role = 'admin' AND email_verified_at IS NOT NULL)
          ORDER BY id",
    )
    .bind(user)
    .fetch_all(conn)
    .await
}
