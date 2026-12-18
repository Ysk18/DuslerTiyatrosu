//! Profile cards for the staff tools (BG-STAFF-02, BG-STAFF-04; decisions 6 and 7), and the one
//! per-viewer lookup behind them and `ProfileService::display_names` / `photo_versions`
//! (BG-PROF-19, SEC-PROF-13).

use std::collections::HashMap;

use async_trait::async_trait;
use identity::{AccessPolicy, ProfileCard, ProfileCards, Scope};
use kernel::{Actor, AppError, UserId};
use sqlx::PgPool;

use crate::{domain, service::photo_version, store};

/// identity's [`ProfileCards`] for the verification queue and the moderation panel. It holds only
/// the pool and the access policy, like [`crate::ReviewSource`], so binding it in
/// `services/api/src/state.rs` makes no reference cycle. Staff get no privacy bypass: the cards
/// follow exactly what `ProfileService::display_names` and `photo_versions` give the viewer.
#[derive(Clone)]
pub struct ProfileCardLookup {
    db: PgPool,
    policy: AccessPolicy,
}

impl ProfileCardLookup {
    pub fn new(db: PgPool, policy: AccessPolicy) -> Self {
        Self { db, policy }
    }
}

#[async_trait]
impl ProfileCards for ProfileCardLookup {
    async fn cards(
        &self,
        viewer: &Actor,
        users: &[UserId],
    ) -> Result<HashMap<UserId, ProfileCard>, AppError> {
        visible_cards(
            &self.db,
            &self.policy,
            Some(viewer),
            users,
            domain::MAX_CARD_USERS,
        )
        .await
    }
}

/// The display name and photo version of each of `users` whose profile (`Scope::Profile`)
/// `viewer` may see and who has at least one of them; everyone else is left out. The one door
/// for names and photos asked by other areas (decision 7), so they can never disagree: blocks
/// either way, suspension, unknown users and the profile level all go through
/// `AccessPolicy::visible_owners`, where staff have no bypass (FR-02.4). More than `bound`
/// distinct users is `Internal` (a caller bug); none reads nothing.
pub(crate) async fn visible_cards(
    db: &PgPool,
    policy: &AccessPolicy,
    viewer: Option<&Actor>,
    users: &[UserId],
    bound: usize,
) -> Result<HashMap<UserId, ProfileCard>, AppError> {
    let users = domain::distinct_users(users, bound)?;
    if users.is_empty() {
        return Ok(HashMap::new());
    }
    let visible = policy
        .visible_owners(viewer, &users, Scope::Profile)
        .await?;
    let visible: Vec<UserId> = users
        .into_iter()
        .filter(|user| visible.contains(user))
        .collect();
    if visible.is_empty() {
        return Ok(HashMap::new());
    }
    let rows = store::profile_cards(db, &visible)
        .await
        .map_err(AppError::internal)?;
    Ok(rows
        .into_iter()
        .map(|(user, display_name, key)| {
            let card = ProfileCard {
                display_name,
                photo_version: key.map(|key| photo_version(&key).to_owned()),
            };
            (user, card)
        })
        .collect())
}
