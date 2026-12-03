//! Movie Nights, their participants, candidates and votes (design sections 3–7).

use sqlx::{PgConnection, PgPool};
use time::OffsetDateTime;
use uuid::Uuid;

/// The foreign key that refuses a film outside the catalogue.
pub const FILM_KEY: &str = "night_candidates_film_id_fkey";

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct NightRow {
    pub id: Uuid,
    pub room_id: Uuid,
    pub created_by: Option<Uuid>,
    pub created_by_name: String,
    pub title: Option<String>,
    pub starts_at: OffsetDateTime,
    pub voting_deadline: OffsetDateTime,
    pub state: String,
    pub winner_film_id: Option<i64>,
    pub ends_at: Option<OffsetDateTime>,
    pub time_changed_at: Option<OffsetDateTime>,
    pub cancel_reason: Option<String>,
}

const COLUMNS: &str = "id, room_id, created_by, created_by_name, title, starts_at, \
     voting_deadline, state, winner_film_id, ends_at, time_changed_at, cancel_reason";

pub struct NewNightRow<'a> {
    pub id: Uuid,
    pub room_id: Uuid,
    pub created_by: Uuid,
    pub created_by_name: &'a str,
    pub title: Option<&'a str>,
    pub starts_at: OffsetDateTime,
    pub voting_deadline: OffsetDateTime,
}

pub async fn insert(conn: &mut PgConnection, row: &NewNightRow<'_>) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO screenings.movie_nights
             (id, room_id, created_by, created_by_name, title, starts_at, voting_deadline)
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(row.id)
    .bind(row.room_id)
    .bind(row.created_by)
    .bind(row.created_by_name)
    .bind(row.title)
    .bind(row.starts_at)
    .bind(row.voting_deadline)
    .execute(conn)
    .await
    .map(|_| ())
}

/// A night that moderation has not removed.
pub async fn find(db: &PgPool, id: Uuid) -> sqlx::Result<Option<NightRow>> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {COLUMNS} FROM screenings.movie_nights WHERE id = $1 AND removed_at IS NULL"
    )))
    .bind(id)
    .fetch_optional(db)
    .await
}

/// Like [`find`], locking the row until the transaction ends.
pub async fn lock(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<Option<NightRow>> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {COLUMNS} FROM screenings.movie_nights
          WHERE id = $1 AND removed_at IS NULL FOR UPDATE"
    )))
    .bind(id)
    .fetch_optional(conn)
    .await
}

/// The room's nights, newest first.
/// `limit` rows from `offset` on.
pub async fn of_room(
    db: &PgPool,
    room: Uuid,
    offset: i64,
    limit: i64,
) -> sqlx::Result<Vec<NightRow>> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {COLUMNS} FROM screenings.movie_nights
          WHERE room_id = $1 AND removed_at IS NULL
          ORDER BY created_at DESC, id DESC
          LIMIT $2 OFFSET $3"
    )))
    .bind(room)
    .bind(limit)
    .bind(offset)
    .fetch_all(db)
    .await
}

/// Joining twice changes nothing.
pub async fn join(conn: &mut PgConnection, night: Uuid, user: Uuid) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO screenings.night_participants (night_id, user_id) VALUES ($1, $2)
         ON CONFLICT DO NOTHING",
    )
    .bind(night)
    .bind(user)
    .execute(conn)
    .await
    .map(|_| ())
}

/// Leaving takes the participant's votes with it (foreign key). False when `user` was not a
/// participant.
pub async fn leave(conn: &mut PgConnection, night: Uuid, user: Uuid) -> sqlx::Result<bool> {
    let done = sqlx::query(
        "DELETE FROM screenings.night_participants WHERE night_id = $1 AND user_id = $2",
    )
    .bind(night)
    .bind(user)
    .execute(conn)
    .await?;
    Ok(done.rows_affected() == 1)
}

#[derive(Debug, Clone, Copy, sqlx::FromRow)]
pub struct ParticipantRow {
    pub night_id: Uuid,
    pub user_id: Uuid,
}

/// The participants of `nights`, in the order they joined.
pub async fn participants(
    conn: &mut PgConnection,
    nights: &[Uuid],
) -> sqlx::Result<Vec<ParticipantRow>> {
    sqlx::query_as(
        "SELECT night_id, user_id FROM screenings.night_participants
          WHERE night_id = ANY($1)
          ORDER BY joined_at, user_id",
    )
    .bind(nights)
    .fetch_all(conn)
    .await
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct CandidateRow {
    pub night_id: Uuid,
    pub film_id: i64,
    pub source: String,
    pub added_by: Option<Uuid>,
    pub added_by_name: Option<String>,
    /// Somebody voted on it, "yes" or "no" (C3).
    pub has_votes: bool,
}

/// The candidates of `nights`, added first first (FR-13.7).
pub async fn candidates(
    conn: &mut PgConnection,
    nights: &[Uuid],
) -> sqlx::Result<Vec<CandidateRow>> {
    sqlx::query_as(
        "SELECT c.night_id, c.film_id, c.source, c.added_by, c.added_by_name,
                EXISTS (SELECT 1 FROM screenings.night_votes v
                         WHERE v.night_id = c.night_id AND v.film_id = c.film_id) AS has_votes
           FROM screenings.night_candidates c
          WHERE c.night_id = ANY($1)
          ORDER BY c.added_at, c.film_id",
    )
    .bind(nights)
    .fetch_all(conn)
    .await
}

pub struct NewCandidate<'a> {
    pub night: Uuid,
    pub film: i64,
    pub source: &'a str,
    pub added_by: Option<Uuid>,
    pub added_by_name: Option<&'a str>,
}

/// Adds a candidate; a film already on the night changes nothing.
pub async fn add_candidate(conn: &mut PgConnection, row: &NewCandidate<'_>) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO screenings.night_candidates (night_id, film_id, source, added_by, added_by_name)
         VALUES ($1, $2, $3, $4, $5)
         ON CONFLICT DO NOTHING",
    )
    .bind(row.night)
    .bind(row.film)
    .bind(row.source)
    .bind(row.added_by)
    .bind(row.added_by_name)
    .execute(conn)
    .await
    .map(|_| ())
}

pub async fn remove_candidates(
    conn: &mut PgConnection,
    night: Uuid,
    films: &[i64],
) -> sqlx::Result<()> {
    sqlx::query("DELETE FROM screenings.night_candidates WHERE night_id = $1 AND film_id = ANY($2)")
        .bind(night)
        .bind(films)
        .execute(conn)
        .await
        .map(|_| ())
}

/// Sets `user`'s vote on a candidate; voting again overwrites it (V1, NFR-32).
pub async fn vote(
    conn: &mut PgConnection,
    night: Uuid,
    film: i64,
    user: Uuid,
    yes: bool,
) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO screenings.night_votes (night_id, film_id, user_id, yes)
         VALUES ($1, $2, $3, $4)
         ON CONFLICT (night_id, film_id, user_id)
         DO UPDATE SET yes = EXCLUDED.yes, voted_at = clock_timestamp()",
    )
    .bind(night)
    .bind(film)
    .bind(user)
    .bind(yes)
    .execute(conn)
    .await
    .map(|_| ())
}

#[derive(Debug, Clone, Copy, sqlx::FromRow)]
pub struct VoteRow {
    pub night_id: Uuid,
    pub film_id: i64,
    pub user_id: Uuid,
    pub yes: bool,
}

pub async fn votes(conn: &mut PgConnection, nights: &[Uuid]) -> sqlx::Result<Vec<VoteRow>> {
    sqlx::query_as(
        "SELECT night_id, film_id, user_id, yes FROM screenings.night_votes
          WHERE night_id = ANY($1)",
    )
    .bind(nights)
    .fetch_all(conn)
    .await
}

/// N6: new times; `ends_at` moves with the start once a winner exists.
pub async fn set_times(
    conn: &mut PgConnection,
    id: Uuid,
    starts_at: OffsetDateTime,
    voting_deadline: OffsetDateTime,
    ends_at: Option<OffsetDateTime>,
    at: OffsetDateTime,
) -> sqlx::Result<()> {
    sqlx::query(
        "UPDATE screenings.movie_nights
            SET starts_at = $2, voting_deadline = $3, ends_at = $4, time_changed_at = $5
          WHERE id = $1",
    )
    .bind(id)
    .bind(starts_at)
    .bind(voting_deadline)
    .bind(ends_at)
    .bind(at)
    .execute(conn)
    .await
    .map(|_| ())
}

/// Cancels a night that is still changeable (D3). False when another step got there first.
pub async fn cancel(conn: &mut PgConnection, id: Uuid, reason: &str) -> sqlx::Result<bool> {
    let done = sqlx::query(
        "UPDATE screenings.movie_nights SET state = 'cancelled', cancel_reason = $2
          WHERE id = $1 AND state IN ('voting', 'awaiting_pick', 'scheduled')",
    )
    .bind(id)
    .bind(reason)
    .execute(conn)
    .await?;
    Ok(done.rows_affected() == 1)
}
