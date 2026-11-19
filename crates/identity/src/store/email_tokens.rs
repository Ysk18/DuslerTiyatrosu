//! `identity.email_tokens`: verification and reset links (only SHA-256 hashes are stored).

use sqlx::PgConnection;
use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Debug, Clone, Copy)]
pub(crate) enum Kind {
    VerifyEmail,
}

impl Kind {
    fn as_db(self) -> &'static str {
        match self {
            Kind::VerifyEmail => "verify_email",
        }
    }
}

pub(crate) async fn insert(
    conn: &mut PgConnection,
    user: Uuid,
    kind: Kind,
    hash: &[u8; 32],
    now: OffsetDateTime,
    expires_at: OffsetDateTime,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO identity.email_tokens (id, user_id, kind, token_hash, created_at, expires_at)
         VALUES ($1, $2, $3::identity.email_token_kind, $4, $5, $6)",
    )
    .bind(Uuid::now_v7())
    .bind(user)
    .bind(kind.as_db())
    .bind(hash.as_slice())
    .bind(now)
    .bind(expires_at)
    .execute(conn)
    .await?;
    Ok(())
}

/// Marks a valid (unused, unexpired) token used and returns its user; `None` otherwise.
pub(crate) async fn consume(
    conn: &mut PgConnection,
    kind: Kind,
    hash: &[u8; 32],
    now: OffsetDateTime,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "UPDATE identity.email_tokens SET used_at = $3
          WHERE token_hash = $1 AND kind = $2::identity.email_token_kind
            AND used_at IS NULL AND expires_at > $3
         RETURNING user_id",
    )
    .bind(hash.as_slice())
    .bind(kind.as_db())
    .bind(now)
    .fetch_optional(conn)
    .await
}

/// Invalidates the user's unused tokens of `kind` (a new link replaces the old ones).
pub(crate) async fn invalidate(
    conn: &mut PgConnection,
    user: Uuid,
    kind: Kind,
    now: OffsetDateTime,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE identity.email_tokens SET used_at = $3
          WHERE user_id = $1 AND kind = $2::identity.email_token_kind AND used_at IS NULL",
    )
    .bind(user)
    .bind(kind.as_db())
    .bind(now)
    .execute(conn)
    .await?;
    Ok(())
}
