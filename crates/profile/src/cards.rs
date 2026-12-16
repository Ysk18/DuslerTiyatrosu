//! Profile cards for the staff tools (BG-STAFF-02, BG-STAFF-04; decisions 6 and 7).

use std::collections::HashMap;

use async_trait::async_trait;
use identity::{AccessPolicy, ProfileCard, ProfileCards};
use kernel::{Actor, AppError, UserId};
use sqlx::PgPool;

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
        // Contract placeholder (BG-STAFF-02): the lookup comes with the logic.
        let _ = (&self.db, &self.policy, viewer, users);
        Ok(HashMap::new())
    }
}
