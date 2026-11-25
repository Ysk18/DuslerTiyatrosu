//! `identity.email_tokens`: verification and reset links (only SHA-256 hashes are stored).

use sqlx::PgConnection;
use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Debug, Clone, Copy)]
pub(crate) enum Kind {
    VerifyEmail,
    ResetPassword,
}

impl Kind {
    fn as_db(self) -> &'static str {
        match self {
            Kind::VerifyEmail => "verify_email",
            Kind::ResetPassword => "reset_password",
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

/// The user of a valid (unused, unexpired) token, without using it up.
pub(crate) async fn find_valid(
    conn: &mut PgConnection,
    kind: Kind,
    hash: &[u8; 32],
    now: OffsetDateTime,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT user_id FROM identity.email_tokens
          WHERE token_hash = $1 AND kind = $2::identity.email_token_kind
            AND used_at IS NULL AND expires_at > $3",
    )
    .bind(hash.as_slice())
    .bind(kind.as_db())
    .bind(now)
    .fetch_optional(conn)
    .await
}

/// A reset link for the account of `email`, in one statement whether or not the account exists
/// (so both answers of `forgot` cost one round trip): locks the user row first (`FOR NO KEY
/// UPDATE`: the lock order of account deletion and reset), invalidates their unused reset tokens
/// and stores the new one. Returns the stored address and username, `None` for an unknown e-mail
/// or an account deleted meanwhile.
pub(crate) async fn issue_reset_token(
    conn: &mut PgConnection,
    email: &str,
    hash: &[u8; 32],
    now: OffsetDateTime,
    expires_at: OffsetDateTime,
) -> Result<Option<(String, String)>, sqlx::Error> {
    sqlx::query_as(
        "WITH target AS (
             SELECT id, email::text AS email, username::text AS username
               FROM identity.users WHERE email = $1::citext
                FOR NO KEY UPDATE
         ), replaced AS (
             UPDATE identity.email_tokens SET used_at = $4
              WHERE user_id IN (SELECT id FROM target)
                AND kind = 'reset_password' AND used_at IS NULL
         ), issued AS (
             INSERT INTO identity.email_tokens
                    (id, user_id, kind, token_hash, created_at, expires_at)
             SELECT $2, id, 'reset_password', $3, $4, $5 FROM target
         )
         SELECT email, username FROM target",
    )
    .bind(email)
    .bind(Uuid::now_v7())
    .bind(hash.as_slice())
    .bind(now)
    .bind(expires_at)
    .fetch_optional(conn)
    .await
}

/// Clean-up: deletes expired and used links. Returns the number deleted.
pub(crate) async fn delete_spent(
    conn: &mut PgConnection,
    now: OffsetDateTime,
) -> Result<u64, sqlx::Error> {
    let deleted = sqlx::query(
        "DELETE FROM identity.email_tokens WHERE expires_at <= $1 OR used_at IS NOT NULL",
    )
    .bind(now)
    .execute(conn)
    .await?;
    Ok(deleted.rows_affected())
}
