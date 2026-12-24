//! SQL on `identity.verification_requests` only.

use kernel::UserId;
use sqlx::{PgExecutor, PgPool, postgres::PgRow, prelude::FromRow};
use time::OffsetDateTime;
use uuid::Uuid;

use super::domain::ValidForm;

/// Columns of one row, in the order [`Row`] reads them.
const COLUMNS: &str = "id, user_id, account_type, description, link, status, created_at, \
                       decided_at, decided_by, decided_by_name, rejection_reason, revoked_at IS NOT NULL AS revoked, \
                       (SELECT username::text FROM identity.users u WHERE u.id = user_id) AS username, \
                       (SELECT created_at FROM identity.users u WHERE u.id = user_id) AS registered_at, \
                       revoked_at, revocation_reason";

/// One stored application.
#[derive(Debug, Clone)]
pub(crate) struct Row {
    pub(crate) id: Uuid,
    pub(crate) user_id: UserId,
    pub(crate) account_type: String,
    pub(crate) description: String,
    pub(crate) link: String,
    pub(crate) status: String,
    pub(crate) created_at: OffsetDateTime,
    pub(crate) decided_at: Option<OffsetDateTime>,
    pub(crate) decided_by: Option<UserId>,
    /// Username of the deciding admin at decision time; kept after the account is deleted.
    pub(crate) decided_by_name: Option<String>,
    pub(crate) rejection_reason: Option<String>,
    pub(crate) revoked: bool,
    /// The applicant's current username (admin answers, W-ADMIN-08).
    pub(crate) username: String,
    /// When the applicant's account was created ("Joined", W-ADMIN-08).
    pub(crate) registered_at: OffsetDateTime,
    pub(crate) revoked_at: Option<OffsetDateTime>,
    pub(crate) revocation_reason: Option<String>,
}

impl FromRow<'_, PgRow> for Row {
    fn from_row(row: &PgRow) -> sqlx::Result<Self> {
        use sqlx::Row as _;
        Ok(Self {
            id: row.try_get("id")?,
            user_id: row.try_get("user_id")?,
            account_type: row.try_get("account_type")?,
            description: row.try_get("description")?,
            link: row.try_get("link")?,
            status: row.try_get("status")?,
            created_at: row.try_get("created_at")?,
            decided_at: row.try_get("decided_at")?,
            decided_by: row.try_get("decided_by")?,
            decided_by_name: row.try_get("decided_by_name")?,
            rejection_reason: row.try_get("rejection_reason")?,
            revoked: row.try_get("revoked")?,
            username: row.try_get("username")?,
            registered_at: row.try_get("registered_at")?,
            revoked_at: row.try_get("revoked_at")?,
            revocation_reason: row.try_get("revocation_reason")?,
        })
    }
}

/// Stores a new pending application. Fails with a unique violation when the user already has
/// a pending one (`verification_requests_one_pending`).
pub(crate) async fn insert(db: &PgPool, user: UserId, form: &ValidForm) -> sqlx::Result<Row> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "INSERT INTO identity.verification_requests (id, user_id, account_type, description, link)
         VALUES ($1, $2, $3, $4, $5) RETURNING {COLUMNS}"
    )))
    .bind(Uuid::now_v7())
    .bind(user)
    .bind(form.account_type.as_db())
    .bind(&form.description)
    .bind(&form.link)
    .fetch_one(db)
    .await
}

/// The user's latest application.
pub(crate) async fn latest_of(db: &PgPool, user: UserId) -> sqlx::Result<Option<Row>> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {COLUMNS} FROM identity.verification_requests
         WHERE user_id = $1 ORDER BY created_at DESC, id DESC LIMIT 1"
    )))
    .bind(user)
    .fetch_optional(db)
    .await
}

pub(crate) async fn get(db: &PgPool, id: Uuid) -> sqlx::Result<Option<Row>> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {COLUMNS} FROM identity.verification_requests WHERE id = $1"
    )))
    .bind(id)
    .fetch_optional(db)
    .await
}

/// Pending applications, oldest first.
pub(crate) async fn pending(db: &PgPool, offset: i64, limit: i64) -> sqlx::Result<Vec<Row>> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {COLUMNS} FROM identity.verification_requests
         WHERE status = 'pending' ORDER BY created_at, id OFFSET $1 LIMIT $2"
    )))
    .bind(offset)
    .bind(limit)
    .fetch_all(db)
    .await
}

/// Records `admin`'s decision (`approved` or `rejected`, with the optional reason of a
/// rejection) if the application is still pending (V9). `None` when it was not pending any
/// more: another admin decided first.
pub(crate) async fn decide(
    db: &PgPool,
    id: Uuid,
    status: &'static str,
    reason: Option<&str>,
    admin: UserId,
) -> sqlx::Result<Option<Row>> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "UPDATE identity.verification_requests
         SET status = $2, decided_at = now(), decided_by = $3, rejection_reason = $4,
             decided_by_name = (SELECT username::text FROM identity.users WHERE id = $3)
         WHERE id = $1 AND status = 'pending' RETURNING {COLUMNS}"
    )))
    .bind(id)
    .bind(status)
    .bind(admin)
    .bind(reason)
    .fetch_optional(db)
    .await
}

/// Revokes the user's approved application with `reason` and returns its id; `None` when the
/// user is not verified.
pub(crate) async fn revoke(
    db: &PgPool,
    user: UserId,
    admin: UserId,
    reason: &str,
) -> sqlx::Result<Option<Uuid>> {
    sqlx::query_scalar(
        "UPDATE identity.verification_requests SET revoked_at = now(), revoked_by = $2,
             revoked_by_name = (SELECT username::text FROM identity.users WHERE id = $2),
             revocation_reason = $3
         WHERE user_id = $1 AND status = 'approved' AND revoked_at IS NULL
         RETURNING id",
    )
    .bind(user)
    .bind(admin)
    .bind(reason)
    .fetch_optional(db)
    .await
}

/// Those of `users` who are verified.
pub(crate) async fn verified_among(
    db: impl PgExecutor<'_>,
    users: &[UserId],
) -> sqlx::Result<Vec<UserId>> {
    let ids: Vec<Uuid> = users.iter().map(|u| u.0).collect();
    sqlx::query_scalar(
        "SELECT user_id FROM identity.verification_requests
         WHERE user_id = ANY($1) AND status = 'approved' AND revoked_at IS NULL",
    )
    .bind(ids)
    .fetch_all(db)
    .await
}

/// How many applications are pending (BG-STAFF-01); the partial index
/// `verification_requests_pending` serves it.
pub(crate) async fn pending_count(db: &PgPool) -> sqlx::Result<i64> {
    sqlx::query_scalar(
        "SELECT count(*) FROM identity.verification_requests WHERE status = 'pending'",
    )
    .fetch_one(db)
    .await
}

/// `(user, account type)` of those of `users` who are verified (BG-SOC-01): the rule of
/// [`verified_among`].
pub(crate) async fn verified_types(
    db: &PgPool,
    users: &[UserId],
) -> sqlx::Result<Vec<(UserId, String)>> {
    let ids: Vec<Uuid> = users.iter().map(|u| u.0).collect();
    sqlx::query_as(
        "SELECT user_id, account_type::text FROM identity.verification_requests
         WHERE user_id = ANY($1) AND status = 'approved' AND revoked_at IS NULL",
    )
    .bind(ids)
    .fetch_all(db)
    .await
}

/// The account type and approval time of `user`'s blue tick, if they are verified.
pub(crate) async fn verified_as(
    db: &PgPool,
    user: UserId,
) -> sqlx::Result<Option<(String, OffsetDateTime)>> {
    sqlx::query_as(
        "SELECT account_type, decided_at FROM identity.verification_requests
         WHERE user_id = $1 AND status = 'approved' AND revoked_at IS NULL",
    )
    .bind(user)
    .fetch_optional(db)
    .await
}
