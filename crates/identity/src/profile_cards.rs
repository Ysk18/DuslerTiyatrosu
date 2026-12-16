//! Profile cards for the staff tools (BG-STAFF-02, BG-STAFF-04; decisions 6 and 7).

use std::collections::HashMap;

use async_trait::async_trait;
use kernel::{Actor, AppError, UserId};

/// A user's display name and photo version from their profile, for the staff tools (verification
/// queue, moderation panel). Implemented by `profile::ProfileCardLookup` (pool and access policy
/// only), bound in `services/api/src/state.rs`. Staff get no privacy bypass (FR-02.4, decision 7):
/// the answer is exactly what `ProfileService::display_names` / `photo_versions` give `viewer`.
#[async_trait]
pub trait ProfileCards: Send + Sync {
    /// Cards of those `users` whose profile (`Scope::Profile`) `viewer` may see and who have a
    /// display name or a photo; everyone else is left out (the tools then show the username).
    /// At most 100 distinct ids (`AppError::Internal` above: a caller bug).
    async fn cards(
        &self,
        viewer: &Actor,
        users: &[UserId],
    ) -> Result<HashMap<UserId, ProfileCard>, AppError>;
}

/// What [`ProfileCards::cards`] gives for one user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileCard {
    pub display_name: Option<String>,
    /// As in profile's `LobbyDto.photo_version`.
    pub photo_version: Option<String>,
}
