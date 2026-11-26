//! Helpers shared by the profile tests.

use kernel::UserId;
use sqlx::PgPool;
use uuid::Uuid;

/// Inserts a verified account without a password and returns its id, so profile rows can
/// reference `identity.users` (ADR 0020). Nobody can log in as it.
///
/// TODO: use `identity::testing::user` once #78 brings it to `develop`; this is the same SQL.
pub async fn new_user(db: &PgPool) -> UserId {
    let id = Uuid::now_v7();
    // The random tail of the v7 id: unique, and within the 3-30 characters of a username.
    let username = format!("t_{}", &id.simple().to_string()[8..]);
    sqlx::query(
        "INSERT INTO identity.users (id, email, username, email_verified_at)
         VALUES ($1, $2, $3, now())",
    )
    .bind(id)
    .bind(format!("{username}@solaris.test"))
    .bind(&username)
    .execute(db)
    .await
    .expect("insert a test user");
    UserId(id)
}
