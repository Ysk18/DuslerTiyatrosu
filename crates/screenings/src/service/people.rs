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

/// Most users one call to the photo port asks about: profile reads at most 200 at once
/// (BG-PROF-19), and "my nights" can name more (20 items, rooms of up to 100 members).
const PHOTOS_PER_CALL: usize = 200;

/// The photo versions `viewer` may see, asked in parts of [`PHOTOS_PER_CALL`]. A photo is
/// decoration: a part that cannot be read goes out with initials instead of failing the answer.
async fn photos_of(
    photos: Option<&dyn ScreeningPhotos>,
    viewer: &Actor,
    users: &[UserId],
) -> HashMap<UserId, String> {
    let Some(photos) = photos else {
        return HashMap::new();
    };
    let mut found = HashMap::new();
    for part in users.chunks(PHOTOS_PER_CALL) {
        match photos.photo_versions(viewer, part).await {
            Ok(versions) => found.extend(versions),
            Err(error) => {
                tracing::warn!(%error, "could not read the profile photos of a screenings answer");
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use async_trait::async_trait;
    use kernel::{Role, SessionId};
    use uuid::Uuid;

    use super::*;

    /// Profile's bound (BG-PROF-19): a call with more users fails, as profile's would.
    const PROFILE_BOUND: usize = 200;

    /// Gives every user a photo; remembers how many users each call asked about.
    #[derive(Default)]
    struct BoundedPhotos {
        calls: Mutex<Vec<usize>>,
    }

    #[async_trait]
    impl ScreeningPhotos for BoundedPhotos {
        async fn photo_versions(
            &self,
            _viewer: &Actor,
            users: &[UserId],
        ) -> Result<HashMap<UserId, String>, AppError> {
            self.calls.lock().unwrap().push(users.len());
            if users.len() > PROFILE_BOUND {
                return Err(AppError::Validation("too many users".into()));
            }
            Ok(users.iter().map(|user| (*user, "v1".to_owned())).collect())
        }
    }

    fn users(count: usize) -> Vec<UserId> {
        (0..count).map(|_| UserId(Uuid::now_v7())).collect()
    }

    /// "My nights" can name more people than profile reads at once (20 items, rooms of up to
    /// 100 members): asked in parts, every one of them still gets their photo.
    #[tokio::test]
    async fn more_people_than_profile_reads_at_once_still_get_their_photos() {
        let photos = BoundedPhotos::default();
        let viewer = Actor {
            id: UserId(Uuid::now_v7()),
            role: Role::User,
            session: SessionId(Uuid::now_v7()),
        };
        let users = users(2 * PROFILE_BOUND + 1);

        let found = photos_of(Some(&photos), &viewer, &users).await;

        assert_eq!(found.len(), users.len());
        let calls = photos.calls.lock().unwrap();
        assert!(
            calls.iter().all(|&asked| asked <= PROFILE_BOUND),
            "{calls:?}"
        );
        assert_eq!(calls.len(), 3, "{calls:?}");
    }
}
