//! SQL of the notification area. Every query targets the `notification` schema only
//! (`scripts/check-schema-boundaries.sh` enforces this in CI).

use std::collections::HashSet;

use sqlx::PgPool;
use time::OffsetDateTime;
use uuid::Uuid;

/// A stored notification, as the list reads it.
#[derive(Debug, sqlx::FromRow)]
pub struct Row {
    pub id: Uuid,
    pub kind: String,
    pub actor_id: Option<Uuid>,
    pub target_kind: String,
    pub target_id: Uuid,
    pub room_id: Option<Uuid>,
    pub detail: Option<String>,
    pub subject: Option<String>,
    pub film_id: Option<i64>,
    pub poster_path: Option<String>,
    pub count: i32,
    pub read: bool,
    pub updated_at: OffsetDateTime,
    /// `insert` stored a new row, rather than changing an unread one; `false` elsewhere.
    #[sqlx(default)]
    pub created: bool,
}

/// A notification to store.
pub struct NewRow<'a> {
    pub recipient: Uuid,
    pub kind: &'a str,
    pub actor: Option<Uuid>,
    pub target_kind: &'a str,
    pub target_id: Uuid,
    pub room: Option<Uuid>,
    pub detail: Option<&'a str>,
    /// What the notice is about, as it was called when the notice was made (BG-SOC-07).
    pub subject: Option<&'a str>,
    /// The film it names and its poster (BG-SOC-08).
    pub film: Option<i64>,
    pub poster_path: Option<&'a str>,
    pub event_key: &'a str,
    pub source: &'a str,
    /// Add to the unread notice with the same key instead of ignoring the event (FR-12.7).
    pub combine: bool,
    /// Give the unread notice with the same key this `detail`, subject and time when its
    /// `detail` differs, instead of ignoring the event: a second removal names its own reason.
    pub refresh: bool,
}

/// The key of `film_id`, to tell a missing film from a missing user.
pub const FILM_KEY: &str = "notifications_film_id_fkey";

const COLUMNS: &str = "id, kind, actor_id, target_kind, target_id, room_id, detail, subject, \
                       film_id, poster_path, count, read_at IS NOT NULL AS read, updated_at";

/// Stores `new` and returns the stored row, or `None` when an unread notice with the same key
/// already has this event (FR-12.6). When `combine` is set, a new event adds 1 to the unread
/// notice's counter and moves its time instead (FR-12.7). When `refresh` is set, another
/// `detail` replaces the unread notice's detail and subject and moves its time; the same
/// `detail` again changes nothing. `Row::created` tells a new row from a changed one.
pub async fn insert(db: &PgPool, new: &NewRow<'_>) -> sqlx::Result<Option<Row>> {
    let sql = format!(
        "INSERT INTO notification.notifications
                (id, recipient_id, kind, actor_id, target_kind, target_id, room_id, detail,
                 event_key, source, subject, film_id, poster_path)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $12, $13, $14)
         ON CONFLICT (recipient_id, event_key) WHERE read_at IS NULL
         DO UPDATE SET count = notification.notifications.count + CASE WHEN $11 THEN 1 ELSE 0 END,
                       source = EXCLUDED.source,
                       detail = CASE WHEN $15 THEN EXCLUDED.detail
                                     ELSE notification.notifications.detail END,
                       subject = CASE WHEN $15 THEN EXCLUDED.subject
                                      ELSE notification.notifications.subject END,
                       film_id = CASE WHEN $15 THEN EXCLUDED.film_id
                                      ELSE notification.notifications.film_id END,
                       poster_path = CASE WHEN $15 THEN EXCLUDED.poster_path
                                          ELSE notification.notifications.poster_path END,
                       updated_at = now()
               WHERE ($11 AND notification.notifications.source <> EXCLUDED.source)
                  OR ($15 AND notification.notifications.detail IS DISTINCT FROM EXCLUDED.detail)
         RETURNING {COLUMNS}, (xmax = 0) AS created"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(Uuid::now_v7())
        .bind(new.recipient)
        .bind(new.kind)
        .bind(new.actor)
        .bind(new.target_kind)
        .bind(new.target_id)
        .bind(new.room)
        .bind(new.detail)
        .bind(new.event_key)
        .bind(new.source)
        .bind(new.combine)
        .bind(new.subject)
        .bind(new.film)
        .bind(new.poster_path)
        .bind(new.refresh)
        .fetch_optional(db)
        .await
}

/// One page of `recipient`'s notifications, newest first, without those caused by `hidden`.
pub async fn page(
    db: &PgPool,
    recipient: Uuid,
    hidden: &[Uuid],
    unread_only: bool,
    limit: i64,
    offset: i64,
) -> sqlx::Result<Vec<Row>> {
    let sql = format!(
        "SELECT {COLUMNS}
           FROM notification.notifications
          WHERE recipient_id = $1 AND (actor_id IS NULL OR actor_id <> ALL($2))
            AND (NOT $3 OR read_at IS NULL)
          ORDER BY updated_at DESC, id DESC
          LIMIT $4 OFFSET $5"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(recipient)
        .bind(hidden)
        .bind(unread_only)
        .bind(limit)
        .bind(offset)
        .fetch_all(db)
        .await
}

/// How many of `recipient`'s notifications are unread, without those caused by `hidden`.
pub async fn unread(db: &PgPool, recipient: Uuid, hidden: &[Uuid]) -> sqlx::Result<i64> {
    sqlx::query_scalar(
        "SELECT count(*)
           FROM notification.notifications
          WHERE recipient_id = $1 AND read_at IS NULL
            AND (actor_id IS NULL OR actor_id <> ALL($2))",
    )
    .bind(recipient)
    .bind(hidden)
    .fetch_one(db)
    .await
}

/// Marks one notification of `recipient` read; `false` when it is not theirs, does not exist
/// or is hidden. Marking a read notification again changes nothing and is `true`.
pub async fn mark_read(
    db: &PgPool,
    id: Uuid,
    recipient: Uuid,
    hidden: &[Uuid],
) -> sqlx::Result<bool> {
    let updated = sqlx::query(
        "UPDATE notification.notifications
            SET read_at = COALESCE(read_at, now())
          WHERE id = $1 AND recipient_id = $2
            AND (actor_id IS NULL OR actor_id <> ALL($3))",
    )
    .bind(id)
    .bind(recipient)
    .bind(hidden)
    .execute(db)
    .await?;
    Ok(updated.rows_affected() == 1)
}

pub async fn mark_all_read(db: &PgPool, recipient: Uuid) -> sqlx::Result<()> {
    sqlx::query(
        "UPDATE notification.notifications SET read_at = now()
          WHERE recipient_id = $1 AND read_at IS NULL",
    )
    .bind(recipient)
    .execute(db)
    .await?;
    Ok(())
}

/// Marks `recipient`'s unread message notices of the private conversation `room` read, without
/// those caused by `hidden` (as `mark_read`); returns their ids (normally one: unread messages
/// combine into one notice).
pub async fn mark_read_of_room(
    db: &PgPool,
    recipient: Uuid,
    room: Uuid,
    hidden: &[Uuid],
) -> sqlx::Result<Vec<Uuid>> {
    sqlx::query_scalar(
        "UPDATE notification.notifications SET read_at = now()
          WHERE recipient_id = $1 AND room_id = $2
            AND kind = 'direct_message' AND read_at IS NULL
            AND (actor_id IS NULL OR actor_id <> ALL($3))
      RETURNING id",
    )
    .bind(recipient)
    .bind(room)
    .bind(hidden)
    .fetch_all(db)
    .await
}

/// A deleted notification: its id and who it was for, so their open clients can be told.
#[derive(Debug, sqlx::FromRow)]
pub struct Deleted {
    pub id: Uuid,
    pub recipient_id: Uuid,
}

/// `user` left or was removed from `room`: their notices of the room go.
pub async fn delete_of_member(db: &PgPool, user: Uuid, room: Uuid) -> sqlx::Result<Vec<Deleted>> {
    sqlx::query_as(
        "DELETE FROM notification.notifications WHERE recipient_id = $1 AND room_id = $2
         RETURNING id, recipient_id",
    )
    .bind(user)
    .bind(room)
    .fetch_all(db)
    .await
}

/// `room` closed: every notice of the room goes.
pub async fn delete_of_room(db: &PgPool, room: Uuid) -> sqlx::Result<Vec<Deleted>> {
    sqlx::query_as(
        "DELETE FROM notification.notifications WHERE room_id = $1 RETURNING id, recipient_id",
    )
    .bind(room)
    .fetch_all(db)
    .await
}

/// Moderation removed a piece of content: the notices that link to it go, except the author's
/// removal notice itself.
pub async fn delete_of_target(
    db: &PgPool,
    target_kind: &str,
    id: Uuid,
) -> sqlx::Result<Vec<Deleted>> {
    sqlx::query_as(
        "DELETE FROM notification.notifications
          WHERE target_kind = $1 AND target_id = $2 AND kind <> 'content_removed'
          RETURNING id, recipient_id",
    )
    .bind(target_kind)
    .bind(id)
    .fetch_all(db)
    .await
}

/// Which of `recipients` already have a notice with `key`, read or not: a release reminder goes
/// once per film and day (FR-06.7).
pub async fn recipients_with_key(
    db: &PgPool,
    recipients: &[Uuid],
    key: &str,
) -> sqlx::Result<HashSet<Uuid>> {
    let rows: Vec<Uuid> = sqlx::query_scalar(
        "SELECT DISTINCT recipient_id FROM notification.notifications
          WHERE recipient_id = ANY($1) AND event_key = $2",
    )
    .bind(recipients)
    .bind(key)
    .fetch_all(db)
    .await?;
    Ok(rows.into_iter().collect())
}

/// `requester` withdrew their pending match request to `target` (#136): `target`'s unread
/// "Match request from …" notice goes. A read one stays.
pub async fn delete_unread_match_request(
    db: &PgPool,
    target: Uuid,
    requester: Uuid,
) -> sqlx::Result<Vec<Deleted>> {
    sqlx::query_as(
        "DELETE FROM notification.notifications
          WHERE recipient_id = $1 AND kind = 'match_requested' AND actor_id = $2
            AND read_at IS NULL
         RETURNING id, recipient_id",
    )
    .bind(target)
    .bind(requester)
    .fetch_all(db)
    .await
}

/// `recipient` answered `requester`'s match request (BG-SOC-05): their unread "Match request
/// from …" notice is read. Returns its id (at most one: one unread notice per pair).
pub async fn mark_read_match_request(
    db: &PgPool,
    recipient: Uuid,
    requester: Uuid,
) -> sqlx::Result<Vec<Uuid>> {
    sqlx::query_scalar(
        "UPDATE notification.notifications SET read_at = now()
          WHERE recipient_id = $1 AND kind = 'match_requested' AND actor_id = $2
            AND read_at IS NULL
         RETURNING id",
    )
    .bind(recipient)
    .bind(requester)
    .fetch_all(db)
    .await
}

/// Deletes `recipient`'s unread notice with `key`, if any (a spoiler mark that was removed).
pub async fn delete_unread_with_key(
    db: &PgPool,
    recipient: Uuid,
    key: &str,
) -> sqlx::Result<Vec<Deleted>> {
    sqlx::query_as(
        "DELETE FROM notification.notifications
          WHERE recipient_id = $1 AND event_key = $2 AND read_at IS NULL
         RETURNING id, recipient_id",
    )
    .bind(recipient)
    .bind(key)
    .fetch_all(db)
    .await
}

/// Deletes the notifications last updated before `before` (FR-12.8).
pub async fn delete_updated_before(db: &PgPool, before: OffsetDateTime) -> sqlx::Result<u64> {
    let deleted = sqlx::query("DELETE FROM notification.notifications WHERE updated_at < $1")
        .bind(before)
        .execute(db)
        .await?;
    Ok(deleted.rows_affected())
}
