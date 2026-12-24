//! The port for profile photos on the people of nights and events (#483). Photos belong to
//! `profile`, which screenings does not depend on, so `services/api` implements this trait
//! (`ProfileScreeningPhotos` in `adapters.rs`) and hands it over with
//! [`crate::ScreeningsService::with_photos`].

use std::collections::HashMap;

use async_trait::async_trait;
use kernel::{Actor, AppError, UserId};

#[async_trait]
pub trait ScreeningPhotos: Send + Sync {
    /// The `photo_version` of each of `users` whose profile photo `viewer` may see (profile's
    /// lobby rule: privacy, blocks, suspension); users without a photo or hidden from `viewer`
    /// are left out. Screenings asks about at most 200 users at a time (profile's bound).
    async fn photo_versions(
        &self,
        viewer: &Actor,
        users: &[UserId],
    ) -> Result<HashMap<UserId, String>, AppError>;
}
