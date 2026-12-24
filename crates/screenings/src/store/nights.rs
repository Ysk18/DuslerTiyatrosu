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
    /// The winner's "yes" votes and how it was decided (BG-SCR-04); set with the winner.
    pub winner_yes: Option<i32>,
    pub decision: Option<String>,
    /// The start before the latest move (BG-SCR-05).
    pub previous_starts_at: Option<OffsetDateTime>,
    /// Who cancelled it and their note (BG-SCR-06).
    pub cancelled_by: Option<Uuid>,
    pub cancelled_by_name: Option<String>,
    pub cancel_note: Option<String>,
}

const COLUMNS: &str = "id, room_id, created_by, created_by_name, title, starts_at, \
     voting_deadline, state, winner_film_id, ends_at, time_changed_at, cancel_reason, \
     winner_yes, decision, previous_starts_at, cancelled_by, cancelled_by_name, cancel_note";

/// Who cancelled a night or an event by hand, and the creator's note (BG-SCR-06).
pub struct Canceller<'a> {
    pub user: Uuid,
    pub name: &'a str,
    pub note: Option<&'a str>,
}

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
/// Open nights of a room (SR-25): voting, waiting for the pick, scheduled or live.
pub async fn open_in_room(conn: &mut PgConnection, room: Uuid) -> sqlx::Result<i64> {
    sqlx::query_scalar(
        "SELECT count(*) FROM screenings.movie_nights
          WHERE room_id = $1 AND removed_at IS NULL
            AND state IN ('voting', 'awaiting_pick', 'scheduled', 'live')",
    )
    .bind(room)
    .fetch_one(conn)
    .await
}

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

/// The open nights `user` takes part in, in `rooms`, not removed: live first, then by the
/// voting deadline (voting) or the start (otherwise), soonest first (BG-SCR-01).
pub async fn mine(
    db: &PgPool,
    user: Uuid,
    rooms: &[Uuid],
    offset: i64,
    limit: i64,
) -> sqlx::Result<Vec<NightRow>> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {COLUMNS} FROM screenings.movie_nights n
           JOIN screenings.night_participants p ON p.night_id = n.id AND p.user_id = $1
          WHERE n.room_id = ANY($2) AND n.removed_at IS NULL
            AND n.state IN ('voting', 'awaiting_pick', 'scheduled', 'live')
          ORDER BY (n.state = 'live') DESC,
                   CASE WHEN n.state = 'voting' THEN n.voting_deadline ELSE n.starts_at END,
                   n.id
          LIMIT $3 OFFSET $4"
    )))
    .bind(user)
    .bind(rooms)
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

/// N6: new times; `ends_at` moves with the start once a winner exists. A deadline moved later
/// gets its voting reminder again (#208 review).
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
            SET previous_starts_at = CASE WHEN starts_at <> $2 THEN starts_at
                                          ELSE previous_starts_at END,
                starts_at = $2, voting_deadline = $3, ends_at = $4, time_changed_at = $5,
                vote_reminder_at = CASE WHEN $3 > voting_deadline THEN NULL
                                        ELSE vote_reminder_at END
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
pub async fn cancel(
    conn: &mut PgConnection,
    id: Uuid,
    reason: &str,
    by: Option<&Canceller<'_>>,
) -> sqlx::Result<bool> {
    let done = sqlx::query(
        "UPDATE screenings.movie_nights
            SET state = 'cancelled', cancel_reason = $2, cancelled_by = $3,
                cancelled_by_name = $4, cancel_note = $5
          WHERE id = $1 AND state IN ('voting', 'awaiting_pick', 'scheduled')",
    )
    .bind(id)
    .bind(reason)
    .bind(by.map(|by| by.user))
    .bind(by.map(|by| by.name))
    .bind(by.and_then(|by| by.note))
    .execute(conn)
    .await?;
    Ok(done.rows_affected() == 1)
}

// ---------------------------------------------------------------------------------------------
// The minute job (design J1 steps 2–4). Every step is one conditional update on the state it
// starts from, so a repeated or concurrent run does it once (D3, NFR-33).
// ---------------------------------------------------------------------------------------------

/// Nights with a step due at `now`, oldest deadline first, at most `limit`.
pub async fn due(db: &PgPool, now: OffsetDateTime, limit: i64) -> sqlx::Result<Vec<Uuid>> {
    sqlx::query_scalar(
        "SELECT id FROM screenings.movie_nights
          WHERE removed_at IS NULL
            AND ((state = 'voting' AND voting_deadline <= $1)
              OR (state IN ('awaiting_pick', 'scheduled') AND starts_at <= $1)
              OR (state = 'live' AND ends_at <= $1))
          ORDER BY least(voting_deadline, starts_at), id
          LIMIT $2",
    )
    .bind(now)
    .bind(limit)
    .fetch_all(db)
    .await
}

/// One candidate in the final count: `(film_id, yes votes, added_at)`, added first first.
pub async fn tally(
    conn: &mut PgConnection,
    night: Uuid,
) -> sqlx::Result<Vec<(i64, i64, OffsetDateTime)>> {
    sqlx::query_as(
        "SELECT c.film_id,
                (SELECT count(*) FROM screenings.night_votes v
                  WHERE v.night_id = c.night_id AND v.film_id = c.film_id AND v.yes),
                c.added_at
           FROM screenings.night_candidates c
          WHERE c.night_id = $1
          ORDER BY c.added_at, c.film_id",
    )
    .bind(night)
    .fetch_all(conn)
    .await
}

/// V6: the winner and the end, from `from` (`voting` or `awaiting_pick`) to `scheduled`.
pub async fn decide(
    conn: &mut PgConnection,
    id: Uuid,
    from: &str,
    winner: i64,
    ends_at: OffsetDateTime,
    yes: i32,
    decision: &str,
) -> sqlx::Result<bool> {
    let done = sqlx::query(
        "UPDATE screenings.movie_nights
            SET state = 'scheduled', winner_film_id = $3, ends_at = $4, winner_yes = $5,
                decision = $6
          WHERE id = $1 AND state = $2",
    )
    .bind(id)
    .bind(from)
    .bind(winner)
    .bind(ends_at)
    .bind(yes)
    .bind(decision)
    .execute(conn)
    .await?;
    Ok(done.rows_affected() == 1)
}

/// A step without data: `from` → `to` (`voting` → `awaiting_pick`, `scheduled` → `live`,
/// `live` → `ended`).
pub async fn advance(
    conn: &mut PgConnection,
    id: Uuid,
    from: &str,
    to: &str,
) -> sqlx::Result<bool> {
    let done =
        sqlx::query("UPDATE screenings.movie_nights SET state = $3 WHERE id = $1 AND state = $2")
            .bind(id)
            .bind(from)
            .bind(to)
            .execute(conn)
            .await?;
    Ok(done.rows_affected() == 1)
}

/// V5: nobody picked before the start (`no_film`).
pub async fn cancel_unpicked(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<bool> {
    let done = sqlx::query(
        "UPDATE screenings.movie_nights SET state = 'cancelled', cancel_reason = 'no_film'
          WHERE id = $1 AND state = 'awaiting_pick'",
    )
    .bind(id)
    .execute(conn)
    .await?;
    Ok(done.rows_affected() == 1)
}

/// A3: the room's nights that are not live, over or cancelled.
pub async fn open_of_room(db: &PgPool, room: Uuid) -> sqlx::Result<Vec<Uuid>> {
    sqlx::query_scalar(
        "SELECT id FROM screenings.movie_nights
          WHERE room_id = $1 AND removed_at IS NULL
            AND state IN ('voting', 'awaiting_pick', 'scheduled')",
    )
    .bind(room)
    .fetch_all(db)
    .await
}

// ---------------------------------------------------------------------------------------------
// Moderation (design M2, FR-15.6)
// ---------------------------------------------------------------------------------------------

/// `(room_id, created_by, title)` of a night that is not removed.
pub async fn snapshot(
    db: &PgPool,
    id: Uuid,
) -> sqlx::Result<Option<(Uuid, Option<Uuid>, String, Option<String>, Option<String>)>> {
    sqlx::query_as(
        "SELECT room_id, created_by, created_by_name, title, cancel_note FROM screenings.movie_nights
          WHERE id = $1 AND removed_at IS NULL",
    )
    .bind(id)
    .fetch_optional(db)
    .await
}

/// A night's room, start and participants for moderation's queue panel (#468), also when it is
/// removed or cancelled.
pub async fn context(db: &PgPool, id: Uuid) -> sqlx::Result<Option<(Uuid, OffsetDateTime, i64)>> {
    sqlx::query_as(
        "SELECT n.room_id, n.starts_at,
                (SELECT count(*) FROM screenings.night_participants p WHERE p.night_id = n.id)
           FROM screenings.movie_nights n
          WHERE n.id = $1",
    )
    .bind(id)
    .fetch_optional(db)
    .await
}

/// Shows a removed night again (SR-19, an Admin's restore). A night the removal cancelled stays
/// cancelled. Its room, or `None` when it was not removed.
pub async fn restore(db: &PgPool, id: Uuid) -> sqlx::Result<Option<Uuid>> {
    sqlx::query_scalar(
        "UPDATE screenings.movie_nights SET removed_at = NULL
          WHERE id = $1 AND removed_at IS NOT NULL
          RETURNING room_id",
    )
    .bind(id)
    .fetch_optional(db)
    .await
}

/// Hides the night from everyone but staff. A night that is not live or over is cancelled
/// (`moderation`); a live one stays live (D2). Removing twice changes nothing. The night's room,
/// or `None` when nothing was removed.
pub async fn remove(db: &PgPool, id: Uuid) -> sqlx::Result<Option<Uuid>> {
    sqlx::query_scalar(
        "UPDATE screenings.movie_nights
            SET removed_at = clock_timestamp(),
                state = CASE WHEN state IN ('voting', 'awaiting_pick', 'scheduled')
                             THEN 'cancelled' ELSE state END,
                cancel_reason = CASE WHEN state IN ('voting', 'awaiting_pick', 'scheduled')
                                     THEN 'moderation' ELSE cancel_reason END
          WHERE id = $1 AND removed_at IS NULL
          RETURNING room_id",
    )
    .bind(id)
    .fetch_optional(db)
    .await
}

/// J1 step 1: marks the voting reminder of up to `limit` open nights whose deadline is within the
/// hour, and returns them as `(id, room_id)`. A conditional update, so each night is reminded
/// once even when two runs overlap (NFR-33).
pub async fn claim_vote_reminders(
    db: &PgPool,
    now: OffsetDateTime,
    limit: i64,
) -> sqlx::Result<Vec<(Uuid, Uuid)>> {
    sqlx::query_as(
        "UPDATE screenings.movie_nights SET vote_reminder_at = $1
          WHERE id IN (SELECT id FROM screenings.movie_nights
                        WHERE state = 'voting' AND removed_at IS NULL
                          AND vote_reminder_at IS NULL
                          AND voting_deadline > $1
                          AND voting_deadline <= $1 + interval '1 hour'
                        ORDER BY voting_deadline, id
                        LIMIT $2
                        FOR UPDATE SKIP LOCKED)
            AND vote_reminder_at IS NULL
        RETURNING id, room_id",
    )
    .bind(now)
    .bind(limit)
    .fetch_all(db)
    .await
}

/// The participants of `night` who have not voted on every candidate (FR-13.12).
pub async fn not_fully_voted(db: &PgPool, night: Uuid) -> sqlx::Result<Vec<Uuid>> {
    sqlx::query_scalar(
        "SELECT p.user_id FROM screenings.night_participants p
          WHERE p.night_id = $1
            AND (SELECT count(*) FROM screenings.night_votes v
                  WHERE v.night_id = $1 AND v.user_id = p.user_id)
              < (SELECT count(*) FROM screenings.night_candidates c WHERE c.night_id = $1)
          ORDER BY p.joined_at, p.user_id",
    )
    .bind(night)
    .fetch_all(db)
    .await
}

/// `(room_id, title, winner_film_id)` of a night in any state, removed included (BG-SCR-08).
pub async fn subject(
    db: &PgPool,
    id: Uuid,
) -> sqlx::Result<Option<(Uuid, Option<String>, Option<i64>)>> {
    sqlx::query_as(
        "SELECT room_id, title, winner_film_id FROM screenings.movie_nights WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(db)
    .await
}
