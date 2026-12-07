//! `identity.role_changes`: the audit of role changes (FR-04.3, FR-04.5).

use kernel::Role;
use sqlx::PgConnection;
use time::OffsetDateTime;
use uuid::Uuid;

/// The database name of a role (`identity.role`).
pub(crate) fn role_to_db(role: Role) -> &'static str {
    match role {
        Role::User => "user",
        Role::Moderator => "moderator",
        Role::Admin => "admin",
    }
}

/// Records that `user` went from `old` to `new`. `by` `None` (with no name) is the operator.
pub(crate) async fn insert(
    conn: &mut PgConnection,
    user: Uuid,
    old: Role,
    new: Role,
    by: Option<(Uuid, &str)>,
    at: OffsetDateTime,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO identity.role_changes
                (id, user_id, old_role, new_role, changed_by, changed_by_name, changed_at)
         VALUES ($1, $2, $3::identity.role, $4::identity.role, $5, $6, $7)",
    )
    .bind(Uuid::now_v7())
    .bind(user)
    .bind(role_to_db(old))
    .bind(role_to_db(new))
    .bind(by.map(|(id, _)| id))
    .bind(by.map(|(_, name)| name))
    .bind(at)
    .execute(conn)
    .await?;
    Ok(())
}
