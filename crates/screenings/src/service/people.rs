//! How nights and events name people: the current username, the blue tick (FR-03.4) and the
//! profile photo the viewer may see (#483).

use std::collections::{HashMap, HashSet};

use identity::{IdentityService, VerificationService};
use kernel::{Actor, AppError, UserId};
use serde::Serialize;
use utoipa::ToSchema;

use crate::photos::ScreeningPhotos;

/// A user as a night or event shows them: a creator, a participant, someone going or who added
/// a candidate. The blue tick shows wherever the name does (FR-03.4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct ScreeningUser {
    #[schema(value_type = uuid::Uuid)]
    pub id: UserId,
    pub username: String,
    pub verified: bool,
    /// `null`: no photo, or the viewer may not see it; show initials. Otherwise the photo is at
    /// `GET /api/profiles/{username}/photo?v={photo_version}` (profile's lobby rule).
    pub photo_version: Option<String>,
}

/// Usernames, blue ticks and photos of the users of one answer, read in three lookups.
pub(crate) struct People {
    names: HashMap<UserId, String>,
    verified: HashSet<UserId>,
    photos: HashMap<UserId, String>,
}

impl People {
    pub(crate) async fn of(
        identity: &IdentityService,
        verification: &VerificationService,
        photos: Option<&dyn ScreeningPhotos>,
        viewer: &Actor,
        users: impl IntoIterator<Item = UserId>,
    ) -> Result<Self, AppError> {
        let users: Vec<UserId> = users
            .into_iter()
            .collect::<HashSet<_>>()
            .into_iter()
            .collect();
        Ok(Self {
            names: identity.usernames(&users).await?,
            verified: verification.is_verified(&users).await?,
            photos: photos_of(photos, viewer, &users).await,
        })
    }

    /// `None` when the account no longer exists.
    pub(crate) fn get(&self, user: UserId) -> Option<ScreeningUser> {
        self.names.get(&user).map(|username| ScreeningUser {
            id: user,
            username: username.clone(),
            verified: self.verified.contains(&user),
            photo_version: self.photos.get(&user).cloned(),
        })
    }
}

/// The photo versions `viewer` may see. A photo is decoration: when they cannot be read, the
/// answer goes out with initials instead of failing.
async fn photos_of(
    photos: Option<&dyn ScreeningPhotos>,
    viewer: &Actor,
    users: &[UserId],
) -> HashMap<UserId, String> {
    let Some(photos) = photos.filter(|_| !users.is_empty()) else {
        return HashMap::new();
    };
    photos
        .photo_versions(viewer, users)
        .await
        .unwrap_or_else(|error| {
            tracing::warn!(%error, "could not read the profile photos of a screenings answer");
            HashMap::new()
        })
}
