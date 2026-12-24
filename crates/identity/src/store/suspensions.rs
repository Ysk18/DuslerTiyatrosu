//! `identity.suspensions`.

use kernel::Role;
use sqlx::PgConnection;
use time::OffsetDateTime;
use uuid::Uuid;

pub(crate) async fn is_active(
    conn: &mut PgConnection,
    user: Uuid,
    now: OffsetDateTime,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM identity.suspensions
                         WHERE user_id = $1 AND lifted_at IS NULL AND starts_at <= $2
                           AND (ends_at IS NULL OR ends_at > $2))",
    )
    .bind(user)
    .bind(now)
    .fetch_one(conn)
    .await
}

/// The active suspension of `user` at `now` (the newest start first): reason, start and end.
pub(crate) async fn active(
    conn: &mut PgConnection,
    user: Uuid,
    now: OffsetDateTime,
) -> Result<Option<(String, OffsetDateTime, Option<OffsetDateTime>)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT reason, starts_at, ends_at FROM identity.suspensions
          WHERE user_id = $1 AND lifted_at IS NULL AND starts_at <= $2
            AND (ends_at IS NULL OR ends_at > $2)
          ORDER BY starts_at DESC LIMIT 1",
    )
    .bind(user)
    .bind(now)
    .fetch_optional(conn)
    .await
}

/// Where a suspension was given (the history's "from the moderation queue", FR-04.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Origin {
    ModerationQueue,
    AdminPanel,
}

impl Origin {
    fn as_db(self) -> &'static str {
        match self {
            Self::ModerationQueue => "moderation_queue",
            Self::AdminPanel => "admin_panel",
        }
    }
}

/// One suspension to record; `ends_at` `None` is indefinite.
pub(crate) struct NewSuspension<'a> {
    pub(crate) user: Uuid,
    pub(crate) reason: &'a str,
    pub(crate) by: Uuid,
    pub(crate) by_name: Option<&'a str>,
    /// The decider's role at this moment, for the history.
    pub(crate) by_role: Role,
    pub(crate) origin: Origin,
    pub(crate) starts_at: OffsetDateTime,
    pub(crate) ends_at: Option<OffsetDateTime>,
}

pub(crate) async fn insert(
    conn: &mut PgConnection,
    new: NewSuspension<'_>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO identity.suspensions
                (id, user_id, reason, suspended_by, suspended_by_name, suspended_by_role,
                 origin, starts_at, ends_at)
         VALUES ($1, $2, $3, $4, $5, $6::identity.role, $7, $8, $9)",
    )
    .bind(Uuid::now_v7())
    .bind(new.user)
    .bind(new.reason)
    .bind(new.by)
    .bind(new.by_name)
    .bind(super::role_changes::role_to_db(new.by_role))
    .bind(new.origin.as_db())
    .bind(new.starts_at)
    .bind(new.ends_at)
    .execute(conn)
    .await?;
    Ok(())
}

/// Lifts the active suspension of `user` at `now`, recording who lifted it and why. `false`
/// when the user has none (never suspended, lifted, or ended by itself).
pub(crate) async fn lift(
    conn: &mut PgConnection,
    user: Uuid,
    by: Uuid,
    by_name: &str,
    reason: &str,
    now: OffsetDateTime,
) -> Result<bool, sqlx::Error> {
    let lifted = sqlx::query(
        "UPDATE identity.suspensions
            SET lifted_at = $2, lifted_by = $3, lifted_by_name = $4, lift_reason = $5
          WHERE user_id = $1 AND lifted_at IS NULL AND starts_at <= $2
            AND (ends_at IS NULL OR ends_at > $2)",
    )
    .bind(user)
    .bind(now)
    .bind(by)
    .bind(by_name)
    .bind(reason)
    .execute(conn)
    .await?;
    Ok(lifted.rows_affected() > 0)
}

/// Every user with an active suspension now, each once. The table holds one row per moderator
/// action, so this is small; it serves aggregates that leave suspended users out (FR-08.7).
pub(crate) async fn active_users(
    conn: &mut PgConnection,
    now: OffsetDateTime,
) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT DISTINCT user_id FROM identity.suspensions
          WHERE lifted_at IS NULL AND starts_at <= $1 AND (ends_at IS NULL OR ends_at > $1)",
    )
    .bind(now)
    .fetch_all(conn)
    .await
}

/// Which of `users` are suspended at `now`.
pub(crate) async fn active_among(
    conn: &mut PgConnection,
    users: &[Uuid],
    now: OffsetDateTime,
) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT DISTINCT user_id FROM identity.suspensions
          WHERE user_id = ANY($1) AND lifted_at IS NULL AND starts_at <= $2
            AND (ends_at IS NULL OR ends_at > $2)",
    )
    .bind(users)
    .bind(now)
    .fetch_all(conn)
    .await
}
