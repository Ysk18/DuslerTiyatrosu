//! How nights and events name people: the current username and the blue tick (FR-03.4).

use std::collections::{HashMap, HashSet};

use identity::{IdentityService, VerificationService};
use kernel::{AppError, UserId};
use serde::Serialize;
use utoipa::ToSchema;

/// A user as a night or event shows them: a creator, a participant, someone going or who added
/// a candidate. The blue tick shows wherever the name does (FR-03.4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct ScreeningUser {
    #[schema(value_type = uuid::Uuid)]
    pub id: UserId,
    pub username: String,
    pub verified: bool,
}

/// Usernames and blue ticks of the users of one answer, read in two lookups.
pub(crate) struct People {
    names: HashMap<UserId, String>,
    verified: HashSet<UserId>,
}

impl People {
    pub(crate) async fn of(
        identity: &IdentityService,
        verification: &VerificationService,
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
        })
    }

    /// `None` when the account no longer exists.
    pub(crate) fn get(&self, user: UserId) -> Option<ScreeningUser> {
        self.names.get(&user).map(|username| ScreeningUser {
            id: user,
            username: username.clone(),
            verified: self.verified.contains(&user),
        })
    }
}
