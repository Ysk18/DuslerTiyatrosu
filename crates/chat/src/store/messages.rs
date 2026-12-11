//! The room timeline: messages and cards.

use sqlx::{PgExecutor, PgPool};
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
}

/// The columns of an [`ItemRow`], as a literal so that queries stay `&'static str`.
macro_rules! item_columns {
    () => {
        "id, room_id, COALESCE(author_id, card_author_id) AS author_id, chat.rfc3339(created_at) AS created_at, body, spoiler, \
         spoiler_film_id, card_kind, card_id, deleted_at IS NOT NULL AS deleted, \
         removed_at IS NOT NULL AS removed"
    };
}

pub async fn insert_message(
    db: impl PgExecutor<'_>,
    id: Uuid,
    room: Uuid,
    author: Uuid,
    body: &str,
    spoiler_film: Option<(bool, Option<i64>)>,
) -> sqlx::Result<()> {
    let (spoiler, film) = spoiler_film.unwrap_or((false, None));
    sqlx::query(
        "INSERT INTO chat.messages (id, room_id, author_id, body, spoiler, spoiler_film_id)
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(id)
    .bind(room)
    .bind(author)
    .bind(body)
    .bind(spoiler)
    .bind(film)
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
    sqlx::query_as(concat!(
        "SELECT ",
        item_columns!(),
        " FROM chat.messages WHERE id = $1"
    ))
    .bind(id)
    .fetch_optional(db)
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
        "SELECT ",
        item_columns!(),
        " FROM chat.messages
          WHERE room_id = $1
            AND ($3 OR removed_at IS NULL)
            AND (author_id IS NULL OR author_id <> ALL($5))
            AND ($2::uuid IS NULL
                 OR (created_at, id) < (SELECT c.created_at, c.id FROM chat.messages c
                                         WHERE c.id = $2 AND c.room_id = $1))
          ORDER BY created_at DESC, id DESC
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
