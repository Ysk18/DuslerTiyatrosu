//! The port for profile photos on chat's user names (BG-CHAT-01). Photos belong to `profile`,
//! which chat does not depend on, so `services/api` implements this trait (`ProfileChatPhotos`
//! in `adapters.rs`) and hands it over with [`crate::ChatService::with_photos`].

use std::collections::HashMap;

use async_trait::async_trait;
use kernel::{Actor, AppError, UserId};

#[async_trait]
pub trait ChatPhotos: Send + Sync {
    /// The `photo_version` of each of `users` whose profile photo `viewer` may see (profile's
    /// lobby rule, `identity::Scope::Profile`); users without a photo or hidden from `viewer`
    /// are left out. `viewer: None` is an anonymous viewer (only public profiles).
    async fn photo_versions(
        &self,
        viewer: Option<&Actor>,
        users: &[UserId],
    ) -> Result<HashMap<UserId, String>, AppError>;
}
