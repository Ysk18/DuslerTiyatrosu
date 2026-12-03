//! The facts `AccessPolicy` decides on, read in one query from `users`, `suspensions`, `blocks`
//! and `privacy_settings`.

use sqlx::PgConnection;
use time::OffsetDateTime;
use uuid::Uuid;

/// One existing owner as `viewer` meets them.
#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct OwnerFacts {
    pub(crate) id: Uuid,
    /// An active suspension at `now`.
    pub(crate) suspended: bool,
    /// A block in either direction between the owner and the viewer (`false` for a guest).
    pub(crate) blocked: bool,
    /// The profile's level as stored (`public` without a row).
    pub(crate) profile: String,
    /// The asked section's level as stored (`public` without a row).
    pub(crate) section: String,
}

/// Facts for every verified user among `owners` (unknown and unverified ids are left out, as
/// for blocking; duplicates count
/// once). `section` is the column of the asked scope, one of the constants of
/// `AccessPolicy` (never user input).
pub(crate) async fn owner_facts(
    conn: &mut PgConnection,
    owners: &[Uuid],
    viewer: Option<Uuid>,
    section: &'static str,
    now: OffsetDateTime,
) -> Result<Vec<OwnerFacts>, sqlx::Error> {
    let sql = format!(
        "SELECT u.id,
                EXISTS (SELECT 1 FROM identity.suspensions s
                         WHERE s.user_id = u.id AND s.lifted_at IS NULL AND s.starts_at <= $2
                           AND (s.ends_at IS NULL OR s.ends_at > $2)) AS suspended,
                EXISTS (SELECT 1 FROM identity.blocks b
                         WHERE (b.blocker = u.id AND b.blocked = $3)
                            OR (b.blocker = $3 AND b.blocked = u.id)) AS blocked,
                COALESCE(p.profile::text, 'public') AS profile,
                COALESCE(p.{section}::text, 'public') AS section
           FROM identity.users u
           LEFT JOIN identity.privacy_settings p ON p.user_id = u.id
          WHERE u.id = ANY($1) AND u.email_verified_at IS NOT NULL"
    );
    // Only the constant column name is formatted in; every value is a bind parameter.
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(owners)
        .bind(now)
        .bind(viewer)
        .fetch_all(conn)
        .await
}

/// Whether a verified user with this id exists.
pub(crate) async fn exists(conn: &mut PgConnection, user: Uuid) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM identity.users
                         WHERE id = $1 AND email_verified_at IS NOT NULL)",
    )
    .bind(user)
    .fetch_one(conn)
    .await
}
