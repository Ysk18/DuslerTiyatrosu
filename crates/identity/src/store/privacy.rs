//! `identity.privacy_settings`. A user without a row has the defaults (all `public`, ratings
//! used for film twins); the first change creates the row.

use sqlx::PgConnection;
use time::OffsetDateTime;
use uuid::Uuid;

/// The stored levels as text (`public`, `matches_only`, `private`) and the twins switch.
#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct PrivacyRow {
    pub(crate) profile: String,
    pub(crate) diary: String,
    pub(crate) reviews: String,
    pub(crate) lists: String,
    pub(crate) watchlist: String,
    pub(crate) stats: String,
    pub(crate) use_ratings_for_twins: bool,
}

const COLUMNS: &str = "profile::text AS profile, diary::text AS diary, reviews::text AS reviews, \
                       lists::text AS lists, watchlist::text AS watchlist, stats::text AS stats, \
                       use_ratings_for_twins";

pub(crate) async fn find(
    conn: &mut PgConnection,
    user: Uuid,
) -> Result<Option<PrivacyRow>, sqlx::Error> {
    let sql = format!("SELECT {COLUMNS} FROM identity.privacy_settings WHERE user_id = $1");
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(user)
        .fetch_optional(conn)
        .await
}

/// What to change; `None` keeps the stored (or default) value. Levels as their database text.
#[derive(Debug, Default)]
pub(crate) struct Change<'a> {
    pub(crate) profile: Option<&'a str>,
    pub(crate) diary: Option<&'a str>,
    pub(crate) reviews: Option<&'a str>,
    pub(crate) lists: Option<&'a str>,
    pub(crate) watchlist: Option<&'a str>,
    pub(crate) stats: Option<&'a str>,
    pub(crate) use_ratings_for_twins: Option<bool>,
}

/// Applies `change` in one statement (creating the row with the defaults first) and returns the
/// settings after it.
pub(crate) async fn upsert(
    conn: &mut PgConnection,
    user: Uuid,
    change: &Change<'_>,
    now: OffsetDateTime,
) -> Result<PrivacyRow, sqlx::Error> {
    let sql = format!(
        "INSERT INTO identity.privacy_settings AS p
                (user_id, profile, diary, reviews, lists, watchlist, stats,
                 use_ratings_for_twins, updated_at)
         VALUES ($1,
                 COALESCE($2::identity.privacy_level, 'public'),
                 COALESCE($3::identity.privacy_level, 'public'),
                 COALESCE($4::identity.privacy_level, 'public'),
                 COALESCE($5::identity.privacy_level, 'public'),
                 COALESCE($6::identity.privacy_level, 'public'),
                 COALESCE($7::identity.privacy_level, 'public'),
                 COALESCE($8, true), $9)
         ON CONFLICT (user_id) DO UPDATE SET
                 profile = COALESCE($2::identity.privacy_level, p.profile),
                 diary = COALESCE($3::identity.privacy_level, p.diary),
                 reviews = COALESCE($4::identity.privacy_level, p.reviews),
                 lists = COALESCE($5::identity.privacy_level, p.lists),
                 watchlist = COALESCE($6::identity.privacy_level, p.watchlist),
                 stats = COALESCE($7::identity.privacy_level, p.stats),
                 use_ratings_for_twins = COALESCE($8, p.use_ratings_for_twins),
                 updated_at = $9
         RETURNING {COLUMNS}"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(user)
        .bind(change.profile)
        .bind(change.diary)
        .bind(change.reviews)
        .bind(change.lists)
        .bind(change.watchlist)
        .bind(change.stats)
        .bind(change.use_ratings_for_twins)
        .bind(now)
        .fetch_one(conn)
        .await
}

/// Every user who turned off "Use my ratings for film twins".
pub(crate) async fn twin_opt_outs(conn: &mut PgConnection) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT user_id FROM identity.privacy_settings WHERE NOT use_ratings_for_twins",
    )
    .fetch_all(conn)
    .await
}
