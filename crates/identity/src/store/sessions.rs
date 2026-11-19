//! `identity.sessions` and `identity.refresh_tokens`.

use sqlx::PgConnection;
use time::OffsetDateTime;
use uuid::Uuid;

pub(crate) async fn insert_session(
    conn: &mut PgConnection,
    id: Uuid,
    user: Uuid,
    now: OffsetDateTime,
    expires_at: OffsetDateTime,
    user_agent: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO identity.sessions (id, user_id, created_at, last_used_at, expires_at, user_agent)
         VALUES ($1, $2, $3, $3, $4, $5)",
    )
    .bind(id)
    .bind(user)
    .bind(now)
    .bind(expires_at)
    .bind(user_agent)
    .execute(conn)
    .await?;
    Ok(())
}

pub(crate) async fn insert_refresh_token(
    conn: &mut PgConnection,
    id: Uuid,
    session: Uuid,
    hash: &[u8; 32],
    now: OffsetDateTime,
    expires_at: OffsetDateTime,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO identity.refresh_tokens (id, session_id, token_hash, created_at, expires_at)
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(id)
    .bind(session)
    .bind(hash.as_slice())
    .bind(now)
    .bind(expires_at)
    .execute(conn)
    .await?;
    Ok(())
}
