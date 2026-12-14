//! Lookups for other areas, which never read `identity.users` themselves.

use std::collections::HashMap;

use kernel::{AppError, UserId};
use uuid::Uuid;

use super::IdentityService;
use crate::store::users;

impl IdentityService {
    /// Current usernames of `ids`; ids without an account are missing from the map. Other
    /// areas use it for the name snapshot next to a user id (ADR 0020) and to show names.
    pub async fn usernames(&self, ids: &[UserId]) -> Result<HashMap<UserId, String>, AppError> {
        if ids.is_empty() {
            return Ok(HashMap::new());
        }
        let ids: Vec<Uuid> = ids.iter().map(|id| id.0).collect();
        let mut conn = self.inner.db.acquire().await?;
        Ok(users::usernames(&mut conn, &ids)
            .await?
            .into_iter()
            .map(|(id, name)| (UserId(id), name))
            .collect())
    }

    /// The account behind a public username, for links like a visited cinema (FR-07.8).
    /// `NotFound` when no verified account has that name; the caller still checks what the
    /// viewer may see with [`crate::AccessPolicy`].
    pub async fn user_id_by_username(&self, username: &str) -> Result<UserId, AppError> {
        let username = username.trim();
        // Not a possible username (3–30 characters, `domain::parse_username`): no query.
        if !(3..=30).contains(&username.len()) {
            return Err(AppError::NotFound);
        }
        let mut conn = self.inner.db.acquire().await?;
        users::verified_id_by_username(&mut conn, username)
            .await?
            .map(UserId)
            .ok_or(AppError::NotFound)
    }
}
