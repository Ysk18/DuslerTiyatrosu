//! SQL of the identity area. Every query targets the `identity` schema only
//! (`scripts/check-schema-boundaries.sh` enforces this in CI).

pub(crate) mod admin_users;
pub(crate) mod blocks;
pub(crate) mod email_tokens;
pub(crate) mod history;
pub(crate) mod oauth;
pub(crate) mod policy;
pub(crate) mod privacy;
pub(crate) mod role_changes;
pub(crate) mod sessions;
pub(crate) mod suspensions;
pub(crate) mod tombstones;
pub(crate) mod users;

/// The constraint a unique violation (23505) hit, if that is what `error` is.
pub(crate) fn unique_violation(error: &sqlx::Error) -> Option<String> {
    let db = error.as_database_error()?;
    (db.code().as_deref() == Some("23505")).then(|| db.constraint().unwrap_or_default().to_owned())
}
