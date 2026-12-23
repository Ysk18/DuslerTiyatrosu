//! The room timeline: messages and cards.

use sqlx::{PgExecutor, PgPool};
use time::OffsetDateTime;
use uuid::Uuid;

/// One timeline item as stored.
#[derive(Debug, sqlx::FromRow)]
pub struct ItemRow {
    pub id: Uuid,
    pub room_id: Uuid,
    /// The text message's author, or the card's; `None` for a card whose creator deleted their
    /// account.
    pub author_id: Option<Uuid>,
    pub created_at: String,
    pub body: Option<String>,
    pub spoiler: bool,
    pub spoiler_film_id: Option<i64>,
    pub card_kind: Option<String>,
    pub card_id: Option<Uuid>,
    pub deleted: bool,
    pub removed: bool,
    /// A room moderator marked it as a spoiler (FR-11.17).
    pub marked: bool,
    /// The message it answers (BG-CHAT-11); the other `quoted_` columns mean nothing without it.
    pub quoted_id: Option<Uuid>,
    pub quoted_author: Option<Uuid>,
    pub quoted_body: Option<String>,
    pub quoted_spoiler: bool,
    pub quoted_deleted: bool,
    pub quoted_removed: bool,
}

/// `SELECT` of [`ItemRow`]s: `chat.messages m` with the message `q` it quotes. A literal, so that
/// queries stay `&'static str`; append the `WHERE`.
macro_rules! select_items {
    () => {
        "SELECT m.id, m.room_id, COALESCE(m.author_id, m.card_author_id) AS author_id,
                chat.rfc3339(m.created_at) AS created_at, m.body, m.spoiler, m.spoiler_film_id,
                m.card_kind, m.card_id, m.deleted_at IS NOT NULL AS deleted,
                m.removed_at IS NOT NULL AS removed,
                EXISTS (SELECT 1 FROM chat.spoiler_marks s WHERE s.message_id = m.id) AS marked,
                q.id AS quoted_id, q.author_id AS quoted_author, q.body AS quoted_body,
                COALESCE(q.spoiler, false)
                  OR EXISTS (SELECT 1 FROM chat.spoiler_marks s WHERE s.message_id = q.id)
                  AS quoted_spoiler,
                q.deleted_at IS NOT NULL AS quoted_deleted,
                q.removed_at IS NOT NULL AS quoted_removed
           FROM chat.messages m
           LEFT JOIN chat.messages q ON q.id = m.reply_to"
    };
}

pub async fn insert_message(
    db: impl PgExecutor<'_>,
    id: Uuid,
    room: Uuid,
    author: Uuid,
    body: &str,
    spoiler_film: Option<(bool, Option<i64>)>,
    reply_to: Option<Uuid>,
) -> sqlx::Result<()> {
    let (spoiler, film) = spoiler_film.unwrap_or((false, None));
    sqlx::query(
        "INSERT INTO chat.messages
                (id, room_id, author_id, body, spoiler, spoiler_film_id, reply_to)
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(id)
    .bind(room)
    .bind(author)
    .bind(body)
    .bind(spoiler)
    .bind(film)
    .bind(reply_to)
    .execute(db)
    .await?;
    Ok(())
}

/// Adds the card `(kind, id)` to `room`'s timeline unless that card already exists. Returns
/// the card's timeline item, the room it is in, and whether this call added it.
pub async fn insert_card(
    db: &PgPool,
    item: Uuid,
    room: Uuid,
    author: Uuid,
    (kind, id): (&str, Uuid),
) -> sqlx::Result<(Uuid, Uuid, bool)> {
    let inserted = sqlx::query(
        "INSERT INTO chat.messages (id, room_id, card_author_id, card_kind, card_id)
         VALUES ($1, $2, $3, $4, $5)
         ON CONFLICT (card_kind, card_id) WHERE card_kind IS NOT NULL DO NOTHING",
    )
    .bind(item)
    .bind(room)
    .bind(author)
    .bind(kind)
    .bind(id)
    .execute(db)
    .await?
    .rows_affected()
        == 1;
    let (existing, in_room): (Uuid, Uuid) = sqlx::query_as(
        "SELECT id, room_id FROM chat.messages WHERE card_kind = $1 AND card_id = $2",
    )
    .bind(kind)
    .bind(id)
    .fetch_one(db)
    .await?;
    Ok((existing, in_room, inserted))
}

pub async fn item(db: &PgPool, id: Uuid) -> sqlx::Result<Option<ItemRow>> {
    sqlx::query_as(concat!(select_items!(), " WHERE m.id = $1"))
        .bind(id)
        .fetch_optional(db)
        .await
}

/// The timeline items `ids`, in no particular order; unknown ids are missing.
pub async fn items(db: &PgPool, ids: &[Uuid]) -> sqlx::Result<Vec<ItemRow>> {
    sqlx::query_as(concat!(select_items!(), " WHERE m.id = ANY($1)"))
        .bind(ids)
        .fetch_all(db)
        .await
}

/// One history page of `room`: up to `limit` items before the item `before`, newest first.
/// Removed items are left out unless `include_removed`. An unknown `before` gives no items.
pub async fn history(
    db: &PgPool,
    room: Uuid,
    before: Option<Uuid>,
    include_removed: bool,
    hidden_authors: &[Uuid],
    limit: i64,
) -> sqlx::Result<Vec<ItemRow>> {
    sqlx::query_as(concat!(
        select_items!(),
        " WHERE m.room_id = $1
            AND ($3 OR m.removed_at IS NULL)
            AND (m.author_id IS NULL OR m.author_id <> ALL($5))
            AND ($2::uuid IS NULL
                 OR (m.created_at, m.id) < (SELECT c.created_at, c.id FROM chat.messages c
                                             WHERE c.id = $2 AND c.room_id = $1))
          ORDER BY m.created_at DESC, m.id DESC
          LIMIT $4"
    ))
    .bind(room)
    .bind(before)
    .bind(include_removed)
    .bind(limit)
    .bind(hidden_authors)
    .fetch_all(db)
    .await
}

/// Marks a message deleted by `by` (FR-11.10). Repeating it changes nothing.
pub async fn delete_message(db: &PgPool, id: Uuid, by: Uuid) -> sqlx::Result<()> {
    sqlx::query(
        "UPDATE chat.messages SET deleted_at = now(), deleted_by = $2
          WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(by)
    .execute(db)
    .await?;
    Ok(())
}

/// `(room, author, text)` of a text message that is neither deleted nor removed.
pub async fn message_snapshot(db: &PgPool, id: Uuid) -> sqlx::Result<Option<(Uuid, Uuid, String)>> {
    sqlx::query_as(
        "SELECT room_id, author_id, body FROM chat.messages
          WHERE id = $1 AND body IS NOT NULL AND deleted_at IS NULL AND removed_at IS NULL",
    )
    .bind(id)
    .fetch_optional(db)
    .await
}

/// A timeline item as a Moderator sees it around a reported message (BG-CHAT-16).
#[derive(Debug, sqlx::FromRow)]
pub struct AroundRow {
    pub id: Uuid,
    pub author_id: Option<Uuid>,
    pub created_at: OffsetDateTime,
    /// `None` for a card or a deleted message.
    pub text: Option<String>,
    pub deleted: bool,
    pub removed: bool,
}

/// The [`AroundRow`]s of the room `$1` next to the message `$2`; append the comparison with it.
macro_rules! select_around {
    () => {
        "SELECT m.id, COALESCE(m.author_id, m.card_author_id) AS author_id, m.created_at,
                CASE WHEN m.deleted_at IS NULL THEN m.body END AS text,
                m.deleted_at IS NOT NULL AS deleted, m.removed_at IS NOT NULL AS removed
           FROM chat.messages m
          WHERE m.room_id = $1
            AND (m.created_at, m.id) "
    };
}

/// `message` with up to `around` items of `room` before it and after it, oldest first, deleted and
/// removed ones included. Only for the staff tools: nothing is hidden here.
pub async fn messages_around(
    db: &PgPool,
    room: Uuid,
    message: Uuid,
    around: i64,
) -> sqlx::Result<Vec<AroundRow>> {
    let mut rows: Vec<AroundRow> = sqlx::query_as(concat!(
        select_around!(),
        "<= (SELECT t.created_at, t.id FROM chat.messages t WHERE t.id = $2)
          ORDER BY m.created_at DESC, m.id DESC
          LIMIT $3"
    ))
    .bind(room)
    .bind(message)
    .bind(around + 1)
    .fetch_all(db)
    .await?;
    rows.reverse();
    let after: Vec<AroundRow> = sqlx::query_as(concat!(
        select_around!(),
        "> (SELECT t.created_at, t.id FROM chat.messages t WHERE t.id = $2)
          ORDER BY m.created_at, m.id
          LIMIT $3"
    ))
    .bind(room)
    .bind(message)
    .bind(around)
    .fetch_all(db)
    .await?;
    rows.extend(after);
    Ok(rows)
}

/// The room a message or card is in, whatever the state of either.
pub async fn room_of_message(db: &PgPool, id: Uuid) -> sqlx::Result<Option<Uuid>> {
    sqlx::query_scalar("SELECT room_id FROM chat.messages WHERE id = $1")
        .bind(id)
        .fetch_optional(db)
        .await
}

/// Removes a message by moderation (FR-15.6) and returns its room if this call removed it.
/// Repeating it changes nothing and returns `None`.
pub async fn remove_message(db: &PgPool, id: Uuid) -> sqlx::Result<Option<Uuid>> {
    sqlx::query_scalar(
        "UPDATE chat.messages SET removed_at = now()
          WHERE id = $1 AND removed_at IS NULL
          RETURNING room_id",
    )
    .bind(id)
    .fetch_optional(db)
    .await
}

/// Shows a removed message again (SR-19, an Admin's restore); its room, or `None` when it was
/// not removed.
pub async fn restore_message(db: &PgPool, id: Uuid) -> sqlx::Result<Option<Uuid>> {
    sqlx::query_scalar(
        "UPDATE chat.messages SET removed_at = NULL
          WHERE id = $1 AND removed_at IS NOT NULL
          RETURNING room_id",
    )
    .bind(id)
    .fetch_optional(db)
    .await
}

/// Marks `message` as a spoiler by `by` (FR-11.17). `false` when it was marked already.
pub async fn insert_spoiler_mark(db: &PgPool, message: Uuid, by: Uuid) -> sqlx::Result<bool> {
    let done = sqlx::query(
        "INSERT INTO chat.spoiler_marks (message_id, marked_by) VALUES ($1, $2)
         ON CONFLICT (message_id) DO NOTHING",
    )
    .bind(message)
    .bind(by)
    .execute(db)
    .await?;
    Ok(done.rows_affected() == 1)
}

/// Removes the spoiler mark of `message`. `false` when it had none.
pub async fn delete_spoiler_mark(db: &PgPool, message: Uuid) -> sqlx::Result<bool> {
    let done = sqlx::query("DELETE FROM chat.spoiler_marks WHERE message_id = $1")
        .bind(message)
        .execute(db)
        .await?;
    Ok(done.rows_affected() == 1)
}

/// A spoiler mark on a message of one author, with what moderation keeps (contract K6).
#[derive(Debug, sqlx::FromRow)]
pub struct MarkRow {
    pub message_id: Uuid,
    pub room_id: Uuid,
    pub room_name: String,
    /// Kept after the author deleted the message (FR-15.12).
    pub body: String,
    pub marked_by: Option<Uuid>,
    pub marked_at: OffsetDateTime,
}

/// The newest `limit` spoiler marks on `author`'s messages made after `since`, oldest first.
pub async fn spoiler_marks_of(
    db: &PgPool,
    author: Uuid,
    since: Option<OffsetDateTime>,
    limit: i64,
) -> sqlx::Result<Vec<MarkRow>> {
    let mut rows: Vec<MarkRow> = sqlx::query_as(
        "SELECT s.message_id, m.room_id, COALESCE(r.name, '') AS room_name, m.body,
                s.marked_by, s.marked_at
           FROM chat.spoiler_marks s
           JOIN chat.messages m ON m.id = s.message_id
           JOIN chat.rooms r ON r.id = m.room_id
          WHERE m.author_id = $1 AND m.body IS NOT NULL
            AND ($2::timestamptz IS NULL OR s.marked_at > $2)
          ORDER BY s.marked_at DESC, s.message_id DESC
          LIMIT $3",
    )
    .bind(author)
    .bind(since)
    .bind(limit)
    .fetch_all(db)
    .await?;
    rows.reverse();
    Ok(rows)
}
