//! The port for profile photos on notifications about a user (#485). Photos belong to `profile`,
//! which `notification` does not depend on, so `services/api` implements this trait
//! (`ProfileNotificationPhotos` in `adapters.rs`) and hands it over with
//! [`crate::NotificationService::with_photos`].

use std::collections::HashMap;

use async_trait::async_trait;
use kernel::{AppError, UserId};

#[async_trait]
pub trait NotificationPhotos: Send + Sync {
    /// The `photo_version` of each of `users` whose profile photo `reader` may see (profile's
    /// lobby rule: privacy, blocks, suspension); users without a photo or hidden from `reader` are
    /// left out. A page of notifications names at most 20 users.
    async fn photo_versions(
        &self,
        reader: UserId,
        users: &[UserId],
    ) -> Result<HashMap<UserId, String>, AppError>;
}
