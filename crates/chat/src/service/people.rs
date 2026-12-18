//! How the routes name users: the current username, the blue tick (FR-03.4, design D15) and the
//! profile photo the reader may see (BG-CHAT-01).

use std::collections::{HashMap, HashSet};

use kernel::{Actor, AppError, UserId};

use super::ChatService;
use crate::domain::ChatUser;

/// The usernames, blue ticks and photos of the users of one answer, read in three lookups.
pub(crate) struct People {
    names: HashMap<UserId, String>,
    verified: HashSet<UserId>,
    photos: HashMap<UserId, String>,
}

impl People {
    /// `None` when the account no longer exists (deleted while the answer was built).
    pub(crate) fn get(&self, user: UserId) -> Option<ChatUser> {
        self.names.get(&user).map(|username| ChatUser {
            id: user,
            username: username.clone(),
            verified: self.verified.contains(&user),
            photo_version: self.photos.get(&user).cloned(),
        })
    }
}

impl ChatService {
    /// The users of one answer as `viewer` sees them. `None` is the anonymous view, for a live
    /// frame: it goes to a whole room, so it carries only what anyone may see (SEC-CHAT-10).
    pub(crate) async fn people(
        &self,
        viewer: Option<&Actor>,
        users: impl IntoIterator<Item = UserId>,
    ) -> Result<People, AppError> {
        let users: Vec<UserId> = users
            .into_iter()
            .collect::<HashSet<_>>()
            .into_iter()
            .collect();
        Ok(People {
            names: self.identity.usernames(&users).await?,
            verified: self.verification.is_verified(&users).await?,
            photos: self.photos_of(viewer, &users).await,
        })
    }

    /// The photo versions `viewer` may see. A photo is decoration: when they cannot be read, the
    /// answer goes out with initials instead of failing.
    async fn photos_of(&self, viewer: Option<&Actor>, users: &[UserId]) -> HashMap<UserId, String> {
        let Some(photos) = self.photos.as_ref().filter(|_| !users.is_empty()) else {
            return HashMap::new();
        };
        photos
            .photo_versions(viewer, users)
            .await
            .unwrap_or_else(|error| {
                tracing::warn!(%error, "could not read the profile photos of a chat answer");
                HashMap::new()
            })
    }
}
