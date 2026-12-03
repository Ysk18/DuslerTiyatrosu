//! `identity.oauth_identities`: Google accounts linked to users (spec §5, auth-google).

use sqlx::PgConnection;
use time::OffsetDateTime;
use uuid::Uuid;

/// The only provider so far.
pub(crate) const GOOGLE: &str = "google";

/// The user the Google account `subject` signs in as.
pub(crate) async fn user_of(
    conn: &mut PgConnection,
    subject: &str,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT user_id FROM identity.oauth_identities WHERE provider = $1 AND subject = $2",
    )
    .bind(GOOGLE)
    .bind(subject)
    .fetch_optional(conn)
    .await
}

/// Links `subject` to `user`. A unique violation names the constraint: the primary key (the
/// Google account is linked to someone) or `oauth_identities_user_id_provider_key` (the user has
/// another Google account).
pub(crate) async fn insert(
    conn: &mut PgConnection,
    subject: &str,
    user: Uuid,
    email: &str,
    now: OffsetDateTime,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO identity.oauth_identities (provider, subject, user_id, email, created_at)
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(GOOGLE)
    .bind(subject)
    .bind(user)
    .bind(email)
    .bind(now)
    .execute(conn)
    .await?;
    Ok(())
}

/// Keeps the Google address shown in the settings current.
pub(crate) async fn update_email(
    conn: &mut PgConnection,
    subject: &str,
    email: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE identity.oauth_identities SET email = $3
          WHERE provider = $1 AND subject = $2 AND email <> $3::citext",
    )
    .bind(GOOGLE)
    .bind(subject)
    .bind(email)
    .execute(conn)
    .await?;
    Ok(())
}

/// The Google account linked to `user`, if any.
pub(crate) async fn subject_of(
    conn: &mut PgConnection,
    user: Uuid,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT subject FROM identity.oauth_identities WHERE provider = $1 AND user_id = $2",
    )
    .bind(GOOGLE)
    .bind(user)
    .fetch_optional(conn)
    .await
}

/// Removes the user's Google link; `false` when there was none.
pub(crate) async fn delete_for_user(
    conn: &mut PgConnection,
    user: Uuid,
) -> Result<bool, sqlx::Error> {
    let deleted =
        sqlx::query("DELETE FROM identity.oauth_identities WHERE provider = $1 AND user_id = $2")
            .bind(GOOGLE)
            .bind(user)
            .execute(conn)
            .await?;
    Ok(deleted.rows_affected() > 0)
}
