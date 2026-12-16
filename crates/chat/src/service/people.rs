//! How the routes name users: the current username and the blue tick (FR-03.4, design D15).

use std::collections::{HashMap, HashSet};

use kernel::{AppError, UserId};

use super::ChatService;
use crate::domain::ChatUser;

/// The usernames and blue ticks of the users of one answer, read in two lookups.
pub(crate) struct People {
    names: HashMap<UserId, String>,
    verified: HashSet<UserId>,
}

impl People {
    /// `None` when the account no longer exists (deleted while the answer was built).
    pub(crate) fn get(&self, user: UserId) -> Option<ChatUser> {
        self.names.get(&user).map(|username| ChatUser {
            id: user,
            username: username.clone(),
            verified: self.verified.contains(&user),
            // Contract placeholder (BG-CHAT-01): the photo comes from `ChatPhotos` with the logic.
            photo_version: None,
        })
    }
}

impl ChatService {
    pub(crate) async fn people(
        &self,
        users: impl IntoIterator<Item = UserId>,
    ) -> Result<People, AppError> {
        let users: Vec<UserId> = users
            .into_iter()
            .collect::<HashSet<_>>()
            .into_iter()
            .collect();
        // Contract placeholder (BG-CHAT-01): `self.photos` is asked with the logic.
        let _ = &self.photos;
        Ok(People {
            names: self.identity.usernames(&users).await?,
            verified: self.verification.is_verified(&users).await?,
        })
    }
}
