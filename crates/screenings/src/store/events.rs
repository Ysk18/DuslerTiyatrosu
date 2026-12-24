//! Film Events and their going lists (design section 8).

use sqlx::{PgConnection, PgPool};
use time::OffsetDateTime;
use uuid::Uuid;

pub use super::nights::Canceller;

/// The foreign key that refuses a film outside the catalogue.
pub const FILM_KEY: &str = "film_events_film_id_fkey";

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct EventRow {
    pub id: Uuid,
    pub room_id: Uuid,
    pub created_by: Option<Uuid>,
    pub created_by_name: String,
    pub film_id: i64,
    pub starts_at: OffsetDateTime,
    pub venue_name: String,
    pub venue_address: String,
    pub festival_url: Option<String>,
    pub ticket_url: Option<String>,
    pub note: Option<String>,
    pub changed_at: Option<OffsetDateTime>,
    pub cancelled_at: Option<OffsetDateTime>,
    pub cancel_reason: Option<String>,
    /// The start before the latest move (BG-SCR-05).
    pub previous_starts_at: Option<OffsetDateTime>,
    /// Who cancelled it and their note (BG-SCR-06).
    pub cancelled_by: Option<Uuid>,
    pub cancelled_by_name: Option<String>,
    pub cancel_note: Option<String>,
}

const COLUMNS: &str = "e.id, e.room_id, e.created_by, e.created_by_name, e.film_id, e.starts_at, \
     e.venue_name, e.venue_address, e.festival_url, e.ticket_url, e.note, e.changed_at, \
     e.cancelled_at, e.cancel_reason, e.previous_starts_at, e.cancelled_by, \
     e.cancelled_by_name, e.cancel_note";

/// The editable fields of an event, as checked by the service (E1, E4).
pub struct EventFields<'a> {
    pub starts_at: OffsetDateTime,
    pub venue_name: &'a str,
    pub venue_address: &'a str,
    pub festival_url: Option<&'a str>,
    pub ticket_url: Option<&'a str>,
    pub note: Option<&'a str>,
}

pub struct NewEventRow<'a> {
    pub id: Uuid,
    pub room_id: Uuid,
    pub created_by: Uuid,
    pub created_by_name: &'a str,
    pub film_id: i64,
    pub fields: EventFields<'a>,
}

pub async fn insert(conn: &mut PgConnection, row: &NewEventRow<'_>) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO screenings.film_events
             (id, room_id, created_by, created_by_name, film_id, starts_at, venue_name,
              venue_address, festival_url, ticket_url, note)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)",
    )
    .bind(row.id)
    .bind(row.room_id)
    .bind(row.created_by)
    .bind(row.created_by_name)
    .bind(row.film_id)
    .bind(row.fields.starts_at)
    .bind(row.fields.venue_name)
    .bind(row.fields.venue_address)
    .bind(row.fields.festival_url)
    .bind(row.fields.ticket_url)
    .bind(row.fields.note)
    .execute(conn)
    .await
    .map(|_| ())
}

/// An event that moderation has not removed.
/// Film Events of a room still to come and not cancelled (SR-25).
pub async fn upcoming_in_room(
    conn: &mut PgConnection,
    room: Uuid,
    now: OffsetDateTime,
) -> sqlx::Result<i64> {
    sqlx::query_scalar(
        "SELECT count(*) FROM screenings.film_events
          WHERE room_id = $1 AND removed_at IS NULL AND cancelled_at IS NULL AND starts_at > $2",
    )
    .bind(room)
    .bind(now)
    .fetch_one(conn)
    .await
}

pub async fn find(db: &PgPool, id: Uuid) -> sqlx::Result<Option<EventRow>> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {COLUMNS} FROM screenings.film_events e WHERE e.id = $1 AND e.removed_at IS NULL"
    )))
    .bind(id)
    .fetch_optional(db)
    .await
}

/// Like [`find`], locking the row until the transaction ends.
pub async fn lock(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<Option<EventRow>> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {COLUMNS} FROM screenings.film_events e
          WHERE e.id = $1 AND e.removed_at IS NULL FOR UPDATE"
    )))
    .bind(id)
    .fetch_optional(conn)
    .await
}

/// The room's events, latest date first: `limit` rows from `offset` on.
pub async fn of_room(
    db: &PgPool,
    room: Uuid,
    offset: i64,
    limit: i64,
) -> sqlx::Result<Vec<EventRow>> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {COLUMNS} FROM screenings.film_events e
          WHERE e.room_id = $1 AND e.removed_at IS NULL
          ORDER BY e.starts_at DESC, e.id DESC
          LIMIT $2 OFFSET $3"
    )))
    .bind(room)
    .bind(limit)
    .bind(offset)
    .fetch_all(db)
    .await
}

/// The events `user` is going to in `rooms`, not cancelled or removed, starting after
/// `since`, soonest first (BG-SCR-02).
pub async fn mine(
    db: &PgPool,
    user: Uuid,
    rooms: &[Uuid],
    since: OffsetDateTime,
    offset: i64,
    limit: i64,
) -> sqlx::Result<Vec<EventRow>> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {COLUMNS} FROM screenings.film_events e
           JOIN screenings.event_participants p ON p.event_id = e.id AND p.user_id = $1
          WHERE e.room_id = ANY($2) AND e.cancelled_at IS NULL AND e.removed_at IS NULL
            AND e.starts_at > $3
          ORDER BY e.starts_at, e.id
          LIMIT $4 OFFSET $5"
    )))
    .bind(user)
    .bind(rooms)
    .bind(since)
    .bind(limit)
    .bind(offset)
    .fetch_all(db)
    .await
}

/// The events `user` marked a ticket for, not cancelled and starting after `since`, soonest
/// first, at most `limit` (E3).
pub async fn with_ticket(
    db: &PgPool,
    user: Uuid,
    since: OffsetDateTime,
    limit: i64,
) -> sqlx::Result<Vec<EventRow>> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {COLUMNS} FROM screenings.film_events e
           JOIN screenings.event_participants p ON p.event_id = e.id
          WHERE p.user_id = $1 AND p.has_ticket
            AND e.cancelled_at IS NULL AND e.removed_at IS NULL AND e.starts_at > $2
          ORDER BY e.starts_at, e.id
          LIMIT $3"
    )))
    .bind(user)
    .bind(since)
    .bind(limit)
    .fetch_all(db)
    .await
}

/// E4: the new details. An event moved later gets its 24-hour reminder again (#208 review);
/// moved earlier, everyone going was reminded already and is told about the change.
pub async fn update(
    conn: &mut PgConnection,
    id: Uuid,
    fields: &EventFields<'_>,
    at: OffsetDateTime,
) -> sqlx::Result<()> {
    sqlx::query(
        "UPDATE screenings.film_events
            SET previous_starts_at = CASE WHEN starts_at <> $2 THEN starts_at
                                          ELSE previous_starts_at END,
                starts_at = $2, venue_name = $3, venue_address = $4, festival_url = $5,
                ticket_url = $6, note = $7, changed_at = $8,
                reminder_at = CASE WHEN $2 > starts_at THEN NULL ELSE reminder_at END
          WHERE id = $1",
    )
    .bind(id)
    .bind(fields.starts_at)
    .bind(fields.venue_name)
    .bind(fields.venue_address)
    .bind(fields.festival_url)
    .bind(fields.ticket_url)
    .bind(fields.note)
    .bind(at)
    .execute(conn)
    .await
    .map(|_| ())
}

pub async fn cancel(
    conn: &mut PgConnection,
    id: Uuid,
    reason: &str,
    at: OffsetDateTime,
    by: Option<&Canceller<'_>>,
) -> sqlx::Result<()> {
    sqlx::query(
        "UPDATE screenings.film_events
            SET cancelled_at = $2, cancel_reason = $3, cancelled_by = $4,
                cancelled_by_name = $5, cancel_note = $6
          WHERE id = $1 AND cancelled_at IS NULL",
    )
    .bind(id)
    .bind(at)
    .bind(reason)
    .bind(by.map(|by| by.user))
    .bind(by.map(|by| by.name))
    .bind(by.and_then(|by| by.note))
    .execute(conn)
    .await
    .map(|_| ())
}

/// One person going: their id and ticket mark.
#[derive(Debug, Clone, Copy, sqlx::FromRow)]
pub struct Going {
    pub event_id: Uuid,
    pub user_id: Uuid,
    pub has_ticket: bool,
}

/// Who is going to each of `events`, in the order they joined.
pub async fn going(db: &PgPool, events: &[Uuid]) -> sqlx::Result<Vec<Going>> {
    sqlx::query_as(
        "SELECT event_id, user_id, has_ticket FROM screenings.event_participants
          WHERE event_id = ANY($1)
          ORDER BY joined_at, user_id",
    )
    .bind(events)
    .fetch_all(db)
    .await
}

/// Adds `user` to the going list; joining twice changes nothing.
pub async fn join(conn: &mut PgConnection, event: Uuid, user: Uuid) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO screenings.event_participants (event_id, user_id) VALUES ($1, $2)
         ON CONFLICT DO NOTHING",
    )
    .bind(event)
    .bind(user)
    .execute(conn)
    .await
    .map(|_| ())
}

/// Takes `user` off the going list, with their ticket mark.
/// False when `user` was not going.
pub async fn leave(conn: &mut PgConnection, event: Uuid, user: Uuid) -> sqlx::Result<bool> {
    let done = sqlx::query(
        "DELETE FROM screenings.event_participants WHERE event_id = $1 AND user_id = $2",
    )
    .bind(event)
    .bind(user)
    .execute(conn)
    .await?;
    Ok(done.rows_affected() == 1)
}

/// Sets the ticket mark of `user`. False when `user` is not going.
pub async fn set_ticket(
    db: &PgPool,
    event: Uuid,
    user: Uuid,
    has_ticket: bool,
) -> sqlx::Result<bool> {
    let done = sqlx::query(
        "UPDATE screenings.event_participants SET has_ticket = $3
          WHERE event_id = $1 AND user_id = $2",
    )
    .bind(event)
    .bind(user)
    .bind(has_ticket)
    .execute(db)
    .await?;
    Ok(done.rows_affected() == 1)
}

/// A3: the room's events that are not cancelled and start after `now`.
pub async fn upcoming_of_room(
    db: &PgPool,
    room: Uuid,
    now: OffsetDateTime,
) -> sqlx::Result<Vec<Uuid>> {
    sqlx::query_scalar(
        "SELECT id FROM screenings.film_events
          WHERE room_id = $1 AND removed_at IS NULL AND cancelled_at IS NULL AND starts_at > $2",
    )
    .bind(room)
    .bind(now)
    .fetch_all(db)
    .await
}

// ---------------------------------------------------------------------------------------------
// Moderation (design M2, FR-15.6)
// ---------------------------------------------------------------------------------------------

/// `(room_id, created_by, created_by_name, venue_name, venue_address, note, festival_url,
/// ticket_url, cancel_note)` of an event that is not removed.
pub type EventSnapshotRow = (
    Uuid,
    Option<Uuid>,
    String,
    String,
    String,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
);

pub async fn snapshot(db: &PgPool, id: Uuid) -> sqlx::Result<Option<EventSnapshotRow>> {
    sqlx::query_as(
        "SELECT room_id, created_by, created_by_name, venue_name, venue_address, note,
                festival_url, ticket_url, cancel_note
           FROM screenings.film_events
          WHERE id = $1 AND removed_at IS NULL",
    )
    .bind(id)
    .fetch_optional(db)
    .await
}

/// An event's room, start and people going for moderation's queue panel (#468), also when it
/// is removed or cancelled.
pub async fn context(db: &PgPool, id: Uuid) -> sqlx::Result<Option<(Uuid, OffsetDateTime, i64)>> {
    sqlx::query_as(
        "SELECT e.room_id, e.starts_at,
                (SELECT count(*) FROM screenings.event_participants p WHERE p.event_id = e.id)
           FROM screenings.film_events e
          WHERE e.id = $1",
    )
    .bind(id)
    .fetch_optional(db)
    .await
}

/// Shows a removed event again (SR-19, an Admin's restore); it stays cancelled. Its room, or
/// `None` when it was not removed.
pub async fn restore(db: &PgPool, id: Uuid) -> sqlx::Result<Option<Uuid>> {
    sqlx::query_scalar(
        "UPDATE screenings.film_events SET removed_at = NULL
          WHERE id = $1 AND removed_at IS NOT NULL
          RETURNING room_id",
    )
    .bind(id)
    .fetch_optional(db)
    .await
}

/// Hides the event from everyone but staff and cancels it (`moderation`) unless it already
/// was. Removing twice changes nothing. The event's room, or `None` when nothing was removed.
pub async fn remove(db: &PgPool, id: Uuid) -> sqlx::Result<Option<Uuid>> {
    sqlx::query_scalar(
        "UPDATE screenings.film_events
            SET removed_at = clock_timestamp(),
                cancelled_at = coalesce(cancelled_at, clock_timestamp()),
                cancel_reason = coalesce(cancel_reason, 'moderation')
          WHERE id = $1 AND removed_at IS NULL
          RETURNING room_id",
    )
    .bind(id)
    .fetch_optional(db)
    .await
}

/// J1 step 5 (E5): marks the reminder of up to `limit` open events that start within 24 hours,
/// and returns them as `(id, room_id)`. A conditional update, so each event is reminded once
/// (NFR-33).
pub async fn claim_reminders(
    db: &PgPool,
    now: OffsetDateTime,
    limit: i64,
) -> sqlx::Result<Vec<(Uuid, Uuid)>> {
    sqlx::query_as(
        "UPDATE screenings.film_events SET reminder_at = $1
          WHERE id IN (SELECT id FROM screenings.film_events
                        WHERE cancelled_at IS NULL AND removed_at IS NULL
                          AND reminder_at IS NULL
                          AND starts_at > $1
                          AND starts_at <= $1 + interval '24 hours'
                        ORDER BY starts_at, id
                        LIMIT $2
                        FOR UPDATE SKIP LOCKED)
            AND reminder_at IS NULL
        RETURNING id, room_id",
    )
    .bind(now)
    .bind(limit)
    .fetch_all(db)
    .await
}

/// `(room_id, film_id, venue_name)` of an event in any state, removed included (BG-SCR-08).
pub async fn subject(db: &PgPool, id: Uuid) -> sqlx::Result<Option<(Uuid, i64, String)>> {
    sqlx::query_as("SELECT room_id, film_id, venue_name FROM screenings.film_events WHERE id = $1")
        .bind(id)
        .fetch_optional(db)
        .await
}
