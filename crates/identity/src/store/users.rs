//! `identity.users`.

use kernel::{Role, UserId};
use sqlx::PgConnection;
use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct UserRow {
    pub(crate) id: Uuid,
    pub(crate) email: String,
    pub(crate) username: String,
    pub(crate) password_hash: Option<String>,
    pub(crate) role: String,
    pub(crate) email_verified_at: Option<OffsetDateTime>,
    pub(crate) created_at: OffsetDateTime,
    /// ISO 3166-1 alpha-2, `TR` by default (FR-05.10).
    pub(crate) country: String,
    /// The linked Google account's address (`oauth_identities`), `None` when none is linked.
    pub(crate) google_email: Option<String>,
    /// When the password was last set (BG-ID-05); `None` without a password or before 2026-12.
    pub(crate) password_changed_at: Option<OffsetDateTime>,
}

impl UserRow {
    pub(crate) fn user_id(&self) -> UserId {
        UserId(self.id)
    }

    pub(crate) fn role(&self) -> Role {
        role_from_db(&self.role)
    }
}

pub(crate) fn role_from_db(role: &str) -> Role {
    match role {
        "admin" => Role::Admin,
        "moderator" => Role::Moderator,
        _ => Role::User,
    }
}

const COLUMNS: &str = "id, email::text AS email, username::text AS username, password_hash, \
                       role::text AS role, email_verified_at, created_at, country, \
                       password_changed_at, \
                       (SELECT o.email::text FROM identity.oauth_identities o \
                         WHERE o.user_id = users.id AND o.provider = 'google') AS google_email";

pub(crate) async fn find_by_email(
    conn: &mut PgConnection,
    email: &str,
    for_update: bool,
) -> Result<Option<UserRow>, sqlx::Error> {
    let lock = if for_update { " FOR UPDATE" } else { "" };
    let sql = format!("SELECT {COLUMNS} FROM identity.users WHERE email = $1::citext{lock}");
    // Only constant fragments are formatted in; the e-mail is a bind parameter.
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(email)
        .fetch_optional(conn)
        .await
}

pub(crate) async fn find_by_id(
    conn: &mut PgConnection,
    id: Uuid,
) -> Result<Option<UserRow>, sqlx::Error> {
    let sql = format!("SELECT {COLUMNS} FROM identity.users WHERE id = $1");
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(conn)
        .await
}

/// Whether `username` belongs to an account other than `except`.
pub(crate) async fn username_taken(
    conn: &mut PgConnection,
    username: &str,
    except: Option<Uuid>,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM identity.users
                         WHERE username = $1::citext AND ($2::uuid IS NULL OR id <> $2))",
    )
    .bind(username)
    .bind(except)
    .fetch_one(conn)
    .await
}

/// Which of `usernames` (allowed names, so lowercase) belong to accounts other than `except`,
/// in one query.
pub(crate) async fn usernames_taken(
    conn: &mut PgConnection,
    usernames: &[String],
    except: Option<Uuid>,
) -> Result<Vec<String>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT lower(username::text) FROM identity.users
          WHERE username = ANY($1::citext[]) AND ($2::uuid IS NULL OR id <> $2)",
    )
    .bind(usernames)
    .bind(except)
    .fetch_all(conn)
    .await
}

pub(crate) async fn insert(
    conn: &mut PgConnection,
    id: Uuid,
    email: &str,
    username: &str,
    password_hash: &str,
    now: OffsetDateTime,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO identity.users
             (id, email, username, password_hash, created_at, updated_at, password_changed_at)
         VALUES ($1, $2, $3, $4, $5, $5, $5)",
    )
    .bind(id)
    .bind(email)
    .bind(username)
    .bind(password_hash)
    .bind(now)
    .execute(conn)
    .await?;
    Ok(())
}

/// A verified account without a password (a first Google sign-in, spec §8.3).
pub(crate) async fn insert_verified_without_password(
    conn: &mut PgConnection,
    id: Uuid,
    email: &str,
    username: &str,
    now: OffsetDateTime,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO identity.users (id, email, username, email_verified_at, created_at, updated_at)
         VALUES ($1, $2, $3, $4, $4, $4)",
    )
    .bind(id)
    .bind(email)
    .bind(username)
    .bind(now)
    .execute(conn)
    .await?;
    Ok(())
}

pub(crate) async fn delete(conn: &mut PgConnection, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM identity.users WHERE id = $1")
        .bind(id)
        .execute(conn)
        .await?;
    Ok(())
}

pub(crate) async fn mark_verified(
    conn: &mut PgConnection,
    id: Uuid,
    now: OffsetDateTime,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE identity.users
            SET email_verified_at = coalesce(email_verified_at, $2), updated_at = $2
          WHERE id = $1",
    )
    .bind(id)
    .bind(now)
    .execute(conn)
    .await?;
    Ok(())
}

/// Locks the user row against deletion and other writes for the rest of the transaction
/// (`FOR NO KEY UPDATE`; sessions can still be created). `false` when the user is gone. Take it
/// before touching the user's tokens or sessions, so every writer locks in the same order as
/// account deletion (user → sessions → tokens).
pub(crate) async fn lock(conn: &mut PgConnection, id: Uuid) -> Result<bool, sqlx::Error> {
    let row: Option<i32> =
        sqlx::query_scalar("SELECT 1 FROM identity.users WHERE id = $1 FOR NO KEY UPDATE")
            .bind(id)
            .fetch_optional(conn)
            .await?;
    Ok(row.is_some())
}

/// Holds the user row against deletion for the rest of the transaction (`FOR KEY SHARE`, the
/// lock a foreign key takes; it blocks nothing else). `false` when the user is gone. Refresh and
/// new sessions take it first, so they lock in the same order as account deletion.
pub(crate) async fn lock_against_delete(
    conn: &mut PgConnection,
    id: Uuid,
) -> Result<bool, sqlx::Error> {
    let row: Option<i32> =
        sqlx::query_scalar("SELECT 1 FROM identity.users WHERE id = $1 FOR KEY SHARE")
            .bind(id)
            .fetch_optional(conn)
            .await?;
    Ok(row.is_some())
}

/// Locks the user row while a session is created (`FOR SHARE`) and returns its password hash:
/// password change and reset (`FOR NO KEY UPDATE`) and deletion (`FOR UPDATE`) wait for it, and
/// it waits for them, so a new session is either seen by their revocation or checked against
/// their result. `None` when the user is gone.
pub(crate) async fn lock_for_new_session(
    conn: &mut PgConnection,
    id: Uuid,
) -> Result<Option<Option<String>>, sqlx::Error> {
    sqlx::query_scalar("SELECT password_hash FROM identity.users WHERE id = $1 FOR SHARE")
        .bind(id)
        .fetch_optional(conn)
        .await
}

/// Replaces the hash only if it is still `old` (the rehash after a login must not undo a
/// password change or reset that committed meanwhile). `false` when it was not replaced.
pub(crate) async fn replace_password_hash(
    conn: &mut PgConnection,
    id: Uuid,
    old: &str,
    new: &str,
    now: OffsetDateTime,
) -> Result<bool, sqlx::Error> {
    let replaced = sqlx::query(
        "UPDATE identity.users SET password_hash = $3, updated_at = $4
          WHERE id = $1 AND password_hash = $2",
    )
    .bind(id)
    .bind(old)
    .bind(new)
    .bind(now)
    .execute(conn)
    .await?;
    Ok(replaced.rows_affected() == 1)
}

/// A password change: replaces the hash only if it is still `old`, the one the change verified,
/// and records the change time. `false` when it was not replaced (a reset or another change
/// committed meanwhile).
pub(crate) async fn change_password_hash(
    conn: &mut PgConnection,
    id: Uuid,
    old: &str,
    new: &str,
    now: OffsetDateTime,
) -> Result<bool, sqlx::Error> {
    let replaced = sqlx::query(
        "UPDATE identity.users SET password_hash = $3, updated_at = $4, password_changed_at = $4
          WHERE id = $1 AND password_hash = $2",
    )
    .bind(id)
    .bind(old)
    .bind(new)
    .bind(now)
    .execute(conn)
    .await?;
    Ok(replaced.rows_affected() == 1)
}

/// Locks the user row (`FOR UPDATE`) and returns the current role; `None` when the user is
/// already gone. Account deletion takes it before anything else (user → sessions → tokens, the
/// order every other writer follows), so a concurrent role change cannot slip between its role
/// check and its write. Suspension and role changes take [`lock_many_for_update`], the same lock.
pub(crate) async fn lock_for_update(
    conn: &mut PgConnection,
    id: Uuid,
) -> Result<Option<Role>, sqlx::Error> {
    let role: Option<String> =
        sqlx::query_scalar("SELECT role::text FROM identity.users WHERE id = $1 FOR UPDATE")
            .bind(id)
            .fetch_optional(conn)
            .await?;
    Ok(role.as_deref().map(role_from_db))
}

/// The operator's demo password (staging demo seed): every account in `users`, whatever its
/// role, so a demo account promoted on staging is rotated too.
pub(crate) async fn set_demo_password_hash(
    conn: &mut PgConnection,
    users: &[Uuid],
    password_hash: &str,
    now: OffsetDateTime,
) -> Result<u64, sqlx::Error> {
    let done = sqlx::query(
        "UPDATE identity.users SET password_hash = $2, updated_at = $3, password_changed_at = $3
          WHERE id = ANY($1)",
    )
    .bind(users)
    .bind(password_hash)
    .bind(now)
    .execute(conn)
    .await?;
    Ok(done.rows_affected())
}

/// The usernames of the accounts in `users` whose role is not `user`, sorted.
pub(crate) async fn staff_usernames(
    conn: &mut PgConnection,
    users: &[Uuid],
) -> Result<Vec<String>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT username::text FROM identity.users
          WHERE id = ANY($1) AND role <> 'user' ORDER BY username",
    )
    .bind(users)
    .fetch_all(conn)
    .await
}

pub(crate) async fn set_password_hash(
    conn: &mut PgConnection,
    id: Uuid,
    password_hash: &str,
    now: OffsetDateTime,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE identity.users SET password_hash = $2, updated_at = $3, password_changed_at = $3
          WHERE id = $1",
    )
    .bind(id)
    .bind(password_hash)
    .bind(now)
    .execute(conn)
    .await?;
    Ok(())
}

pub(crate) async fn set_username(
    conn: &mut PgConnection,
    id: Uuid,
    username: &str,
    now: OffsetDateTime,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE identity.users SET username = $2, updated_at = $3 WHERE id = $1")
        .bind(id)
        .bind(username)
        .bind(now)
        .execute(conn)
        .await?;
    Ok(())
}

pub(crate) async fn set_country(
    conn: &mut PgConnection,
    id: Uuid,
    country: &str,
    now: OffsetDateTime,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE identity.users SET country = $2, updated_at = $3 WHERE id = $1")
        .bind(id)
        .bind(country)
        .bind(now)
        .execute(conn)
        .await?;
    Ok(())
}

/// Deletes a user unless it is an Admin (ADR 0020); every user FK cascades or sets NULL.
/// `false` when no row was deleted.
pub(crate) async fn delete_unless_admin(
    conn: &mut PgConnection,
    id: Uuid,
) -> Result<bool, sqlx::Error> {
    let deleted = sqlx::query("DELETE FROM identity.users WHERE id = $1 AND role <> 'admin'")
        .bind(id)
        .execute(conn)
        .await?;
    Ok(deleted.rows_affected() == 1)
}

/// Clean-up: deletes accounts still unverified that were created before `cutoff` (SEC-32).
pub(crate) async fn delete_unverified_created_before(
    conn: &mut PgConnection,
    cutoff: OffsetDateTime,
) -> Result<u64, sqlx::Error> {
    let deleted = sqlx::query(
        "DELETE FROM identity.users WHERE email_verified_at IS NULL AND created_at <= $1",
    )
    .bind(cutoff)
    .execute(conn)
    .await?;
    Ok(deleted.rows_affected())
}
pub(crate) async fn set_role_admin(conn: &mut PgConnection, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE identity.users SET role = 'admin', updated_at = now() WHERE id = $1")
        .bind(id)
        .execute(conn)
        .await?;
    Ok(())
}

/// Current usernames of `ids`; ids without an account are missing.
pub(crate) async fn usernames(
    conn: &mut PgConnection,
    ids: &[Uuid],
) -> Result<Vec<(Uuid, String)>, sqlx::Error> {
    sqlx::query_as("SELECT id, username::text FROM identity.users WHERE id = ANY($1)")
        .bind(ids)
        .fetch_all(conn)
        .await
}

/// A row of [`staff_cards`].
#[derive(sqlx::FromRow)]
pub(crate) struct StaffCardRow {
    pub(crate) id: Uuid,
    pub(crate) username: String,
    pub(crate) role: String,
    pub(crate) created_at: OffsetDateTime,
    pub(crate) suspensions: i64,
    pub(crate) suspended_now: bool,
}

/// Verified accounts among `ids` with how many suspensions they ever had and whether one is
/// active at `now` (the condition of `suspensions::is_active`), in one query.
pub(crate) async fn staff_cards(
    conn: &mut PgConnection,
    ids: &[Uuid],
    now: OffsetDateTime,
) -> Result<Vec<StaffCardRow>, sqlx::Error> {
    sqlx::query_as(
        "SELECT u.id, u.username::text AS username, u.role::text AS role, u.created_at,
                s.total AS suspensions, s.active AS suspended_now
           FROM identity.users u
           LEFT JOIN LATERAL (
               SELECT count(*) AS total,
                      coalesce(bool_or(lifted_at IS NULL AND starts_at <= $2
                                       AND (ends_at IS NULL OR ends_at > $2)), false) AS active
                 FROM identity.suspensions WHERE user_id = u.id
           ) s ON true
          WHERE u.id = ANY($1) AND u.email_verified_at IS NOT NULL",
    )
    .bind(ids)
    .bind(now)
    .fetch_all(conn)
    .await
}

/// The id of the verified account named `username` (compared case-insensitively). Pending
/// registrations are not found: nobody can visit an account that does not exist yet.
pub(crate) async fn verified_id_by_username(
    conn: &mut PgConnection,
    username: &str,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT id FROM identity.users
         WHERE username = $1::citext AND email_verified_at IS NOT NULL",
    )
    .bind(username)
    .fetch_optional(conn)
    .await
}

/// A user row locked by [`lock_many_for_update`].
#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct LockedUser {
    pub(crate) id: Uuid,
    pub(crate) username: String,
    role: String,
    /// Unverified accounts do not exist for the policy and the admin tools.
    pub(crate) verified: bool,
}

impl LockedUser {
    pub(crate) fn role(&self) -> Role {
        role_from_db(&self.role)
    }
}

/// Locks the rows of `ids` (`FOR UPDATE`) in id order, so two transactions locking the same
/// pair never deadlock, and returns those that exist. A role change locks the acting Admin's
/// row with the target's and reads the Admin's role again under the lock.
pub(crate) async fn lock_many_for_update(
    conn: &mut PgConnection,
    ids: &[Uuid],
) -> Result<Vec<LockedUser>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, username::text AS username, role::text AS role,
                email_verified_at IS NOT NULL AS verified
           FROM identity.users WHERE id = ANY($1) ORDER BY id FOR UPDATE",
    )
    .bind(ids)
    .fetch_all(conn)
    .await
}

/// Gives `id` the role `role`.
pub(crate) async fn set_role(
    conn: &mut PgConnection,
    id: Uuid,
    role: Role,
    now: OffsetDateTime,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE identity.users SET role = $2::identity.role, updated_at = $3 WHERE id = $1",
    )
    .bind(id)
    .bind(super::role_changes::role_to_db(role))
    .bind(now)
    .execute(conn)
    .await?;
    Ok(())
}

/// Verified accounts (the admin statistics' users, FR-04.7).
pub(crate) async fn count_verified(conn: &mut PgConnection) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT count(*) FROM identity.users WHERE email_verified_at IS NOT NULL")
        .fetch_one(conn)
        .await
}
