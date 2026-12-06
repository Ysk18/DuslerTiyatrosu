//! `identity.passkeys` and `identity.webauthn_challenges` (spec §5, §31). JSON columns are
//! bound and read as text (`$n::jsonb`, `col::text`): the workspace's sqlx has no `json` feature.

// The use cases arrive with the routes (auth-passkey `--api`); this allowance goes with them.
#![allow(dead_code)]

use sqlx::PgConnection;
use time::OffsetDateTime;
use uuid::Uuid;

/// The two ceremonies a challenge belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Ceremony {
    Register,
    Login,
}

impl Ceremony {
    fn as_str(self) -> &'static str {
        match self {
            Self::Register => "register",
            Self::Login => "login",
        }
    }
}

/// A stored passkey. `passkey` is webauthn-rs' `Passkey` as JSON.
#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct PasskeyRow {
    pub(crate) id: Uuid,
    pub(crate) user_id: Uuid,
    pub(crate) passkey: String,
    pub(crate) name: String,
    pub(crate) aaguid: Option<Uuid>,
    pub(crate) created_at: OffsetDateTime,
    pub(crate) last_used_at: Option<OffsetDateTime>,
}

const COLUMNS: &str =
    "id, user_id, passkey::text AS passkey, name, aaguid, created_at, last_used_at";

pub(crate) async fn insert_challenge(
    conn: &mut PgConnection,
    id: Uuid,
    user: Option<Uuid>,
    ceremony: Ceremony,
    state: &str,
    now: OffsetDateTime,
    expires_at: OffsetDateTime,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO identity.webauthn_challenges (id, user_id, kind, state, created_at, expires_at)
         VALUES ($1, $2, $3, $4::jsonb, $5, $6)",
    )
    .bind(id)
    .bind(user)
    .bind(ceremony.as_str())
    .bind(state)
    .bind(now)
    .bind(expires_at)
    .execute(conn)
    .await?;
    Ok(())
}

/// Takes (deletes) the challenge `id` of `ceremony` owned by `user` (`None` for a login) and
/// returns its state and expiry. Single use: a second take finds nothing, whatever the first one
/// led to. A challenge of the other ceremony or another user is left alone and `None`.
pub(crate) async fn take_challenge(
    conn: &mut PgConnection,
    id: Uuid,
    ceremony: Ceremony,
    user: Option<Uuid>,
) -> Result<Option<(String, OffsetDateTime)>, sqlx::Error> {
    sqlx::query_as(
        "DELETE FROM identity.webauthn_challenges
          WHERE id = $1 AND kind = $2 AND user_id IS NOT DISTINCT FROM $3
         RETURNING state::text, expires_at",
    )
    .bind(id)
    .bind(ceremony.as_str())
    .bind(user)
    .fetch_optional(conn)
    .await
}

/// Deletes the challenges that expired before `now` (the hourly clean-up).
pub(crate) async fn delete_expired_challenges(
    conn: &mut PgConnection,
    now: OffsetDateTime,
) -> Result<u64, sqlx::Error> {
    let done = sqlx::query("DELETE FROM identity.webauthn_challenges WHERE expires_at <= $1")
        .bind(now)
        .execute(conn)
        .await?;
    Ok(done.rows_affected())
}

/// The user's passkeys, newest first.
pub(crate) async fn list(
    conn: &mut PgConnection,
    user: Uuid,
) -> Result<Vec<PasskeyRow>, sqlx::Error> {
    let sql = format!(
        "SELECT {COLUMNS} FROM identity.passkeys WHERE user_id = $1 ORDER BY created_at DESC, id DESC"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(user)
        .fetch_all(conn)
        .await
}

/// The credential ids of the user's passkeys (the browser's exclude list).
pub(crate) async fn credential_ids(
    conn: &mut PgConnection,
    user: Uuid,
) -> Result<Vec<Vec<u8>>, sqlx::Error> {
    sqlx::query_scalar("SELECT credential_id FROM identity.passkeys WHERE user_id = $1")
        .bind(user)
        .fetch_all(conn)
        .await
}

pub(crate) async fn count(conn: &mut PgConnection, user: Uuid) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT count(*) FROM identity.passkeys WHERE user_id = $1")
        .bind(user)
        .fetch_one(conn)
        .await
}

/// A new passkey row (what [`insert`] stores).
pub(crate) struct NewPasskey<'a> {
    pub(crate) id: Uuid,
    pub(crate) user: Uuid,
    pub(crate) credential_id: &'a [u8],
    pub(crate) passkey: &'a str,
    pub(crate) name: &'a str,
    pub(crate) aaguid: Option<Uuid>,
    pub(crate) now: OffsetDateTime,
}

/// Inserts a passkey. A credential id that is already stored is a unique violation
/// (`passkeys_credential_id_key`).
pub(crate) async fn insert(
    conn: &mut PgConnection,
    new: NewPasskey<'_>,
) -> Result<PasskeyRow, sqlx::Error> {
    let sql = format!(
        "INSERT INTO identity.passkeys (id, user_id, credential_id, passkey, name, aaguid, created_at)
         VALUES ($1, $2, $3, $4::jsonb, $5, $6, $7)
         RETURNING {COLUMNS}"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(new.id)
        .bind(new.user)
        .bind(new.credential_id)
        .bind(new.passkey)
        .bind(new.name)
        .bind(new.aaguid)
        .bind(new.now)
        .fetch_one(conn)
        .await
}

/// The passkey with `credential_id`, only if it belongs to `user` (the user handle the
/// authenticator sent): a credential presented with another account's handle is not found.
pub(crate) async fn find_for_login(
    conn: &mut PgConnection,
    credential_id: &[u8],
    user: Uuid,
) -> Result<Option<PasskeyRow>, sqlx::Error> {
    let sql = format!(
        "SELECT {COLUMNS} FROM identity.passkeys WHERE credential_id = $1 AND user_id = $2"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(credential_id)
        .bind(user)
        .fetch_optional(conn)
        .await
}

/// Records a login with passkey `id`: the time, and the updated `Passkey` JSON when its counter
/// or flags moved. `false` when the passkey is gone.
pub(crate) async fn record_login(
    conn: &mut PgConnection,
    id: Uuid,
    passkey: Option<&str>,
    now: OffsetDateTime,
) -> Result<bool, sqlx::Error> {
    let done = sqlx::query(
        "UPDATE identity.passkeys
            SET last_used_at = $3, passkey = COALESCE($2::jsonb, passkey)
          WHERE id = $1",
    )
    .bind(id)
    .bind(passkey)
    .bind(now)
    .execute(conn)
    .await?;
    Ok(done.rows_affected() == 1)
}

/// Renames the user's passkey `id`; `None` when it is not theirs or does not exist.
pub(crate) async fn rename(
    conn: &mut PgConnection,
    id: Uuid,
    user: Uuid,
    name: &str,
) -> Result<Option<PasskeyRow>, sqlx::Error> {
    let sql = format!(
        "UPDATE identity.passkeys SET name = $3 WHERE id = $1 AND user_id = $2 RETURNING {COLUMNS}"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(user)
        .bind(name)
        .fetch_optional(conn)
        .await
}

/// Deletes the user's passkey `id`; `false` when it is not theirs or does not exist.
pub(crate) async fn delete(
    conn: &mut PgConnection,
    id: Uuid,
    user: Uuid,
) -> Result<bool, sqlx::Error> {
    let done = sqlx::query("DELETE FROM identity.passkeys WHERE id = $1 AND user_id = $2")
        .bind(id)
        .bind(user)
        .execute(conn)
        .await?;
    Ok(done.rows_affected() == 1)
}

/// Whether the user still has passkey `id` (re-checked when a passkey login starts a session).
pub(crate) async fn exists(
    conn: &mut PgConnection,
    id: Uuid,
    user: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM identity.passkeys WHERE id = $1 AND user_id = $2)",
    )
    .bind(id)
    .bind(user)
    .fetch_one(conn)
    .await
}
