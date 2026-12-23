//! `identity.deletion_tombstones`: hashes of a deleted account's e-mail address and username,
//! held for 30 days (SR-29, ADR 0036).

use sqlx::PgConnection;
use time::OffsetDateTime;
use uuid::Uuid;

pub(crate) async fn insert(
    conn: &mut PgConnection,
    email_hash: &[u8; 32],
    username_hash: &[u8; 32],
    now: OffsetDateTime,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO identity.deletion_tombstones (id, email_hash, username_hash, deleted_at)
         VALUES ($1, $2, $3, $4)",
    )
    .bind(Uuid::now_v7())
    .bind(email_hash.as_slice())
    .bind(username_hash.as_slice())
    .bind(now)
    .execute(conn)
    .await?;
    Ok(())
}

/// Whether an account with this e-mail hash was deleted after `since`.
pub(crate) async fn email_held(
    conn: &mut PgConnection,
    email_hash: &[u8; 32],
    since: OffsetDateTime,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM identity.deletion_tombstones
                         WHERE email_hash = $1 AND deleted_at > $2)",
    )
    .bind(email_hash.as_slice())
    .bind(since)
    .fetch_one(conn)
    .await
}

/// Which of `username_hashes` belong to accounts deleted after `since`, in one query.
pub(crate) async fn usernames_held(
    conn: &mut PgConnection,
    username_hashes: &[[u8; 32]],
    since: OffsetDateTime,
) -> Result<Vec<Vec<u8>>, sqlx::Error> {
    let hashes: Vec<Vec<u8>> = username_hashes.iter().map(|hash| hash.to_vec()).collect();
    sqlx::query_scalar(
        "SELECT DISTINCT username_hash FROM identity.deletion_tombstones
          WHERE username_hash = ANY($1) AND deleted_at > $2",
    )
    .bind(hashes)
    .bind(since)
    .fetch_all(conn)
    .await
}

/// Clean-up: deletes the tombstones of deletions at or before `cutoff`. Returns how many.
pub(crate) async fn delete_made_before(
    conn: &mut PgConnection,
    cutoff: OffsetDateTime,
) -> Result<u64, sqlx::Error> {
    let deleted = sqlx::query("DELETE FROM identity.deletion_tombstones WHERE deleted_at <= $1")
        .bind(cutoff)
        .execute(conn)
        .await?;
    Ok(deleted.rows_affected())
}
