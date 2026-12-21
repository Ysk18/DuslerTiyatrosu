//! Lookups for other areas, which never read `identity.users` themselves.

use std::collections::HashMap;

use kernel::{Actor, AppError, Role, UserId};
use time::OffsetDateTime;
use uuid::Uuid;

use super::IdentityService;
use crate::{UserRole, store::users};

/// What the moderation tools show about users (W-MOD-01, W-MOD-04; BG-STAFF-04). Moderator or
/// Admin only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StaffUserCard {
    pub username: String,
    pub role: UserRole,
    /// Account creation ("Member since").
    pub joined_at: OffsetDateTime,
    /// Every suspension ever given (queue and admin panel), lifted and ended ones included.
    pub suspensions: i64,
    /// Under an active suspension now.
    pub suspended_now: bool,
}

/// Most distinct users one [`IdentityService::staff_user_cards`] call takes.
const STAFF_CARDS_MAX: usize = 100;

impl IdentityService {
    /// Cards of verified accounts among `users` (at most 100); others are left out
    /// (BG-STAFF-04, BG-STAFF-07). `Forbidden` for a caller below Moderator.
    pub async fn staff_user_cards(
        &self,
        actor: &Actor,
        users: &[UserId],
    ) -> Result<HashMap<UserId, StaffUserCard>, AppError> {
        actor.require(Role::Moderator)?;
        let mut ids: Vec<Uuid> = users.iter().map(|user| user.0).collect();
        ids.sort_unstable();
        ids.dedup();
        if ids.len() > STAFF_CARDS_MAX {
            return Err(AppError::internal(format!(
                "staff_user_cards takes at most {STAFF_CARDS_MAX} users, got {}",
                ids.len()
            )));
        }
        if ids.is_empty() {
            return Ok(HashMap::new());
        }
        let now = self.now();
        let mut conn = self.inner.db.acquire().await?;
        Ok(users::staff_cards(&mut conn, &ids, now)
            .await?
            .into_iter()
            .map(|row| {
                (
                    UserId(row.id),
                    StaffUserCard {
                        username: row.username,
                        role: UserRole::from(users::role_from_db(&row.role)),
                        joined_at: row.created_at,
                        suspensions: row.suspensions,
                        suspended_now: row.suspended_now,
                    },
                )
            })
            .collect())
    }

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
