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
}
