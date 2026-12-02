//! `AccessPolicy`: the single implementation of block, privacy and suspension rules (identity
//! auth spec §11.2, ADR 0013). Hidden content answers `NotFound`, never `Forbidden`.
//!
//! **First version (auth-core):** all signatures exist so other areas call them in the right
//! places now. Suspension is real (rules 1, 2 and 4); there are no block or privacy tables yet,
//! so every section is `public`, nobody is blocked and nobody opted out of film twins.
//! authz-policy makes them real without changing these signatures.

use std::{collections::HashSet, sync::Arc};

use kernel::{Actor, AppError, Role, UserId};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    config::Clock,
    store::{blocks, privacy, suspensions},
};

/// The six privacy sections of a profile (FR-02.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Scope {
    Profile,
    Diary,
    Reviews,
    Lists,
    Watchlist,
    Stats,
}

impl Scope {
    pub const ALL: [Scope; 6] = [
        Scope::Profile,
        Scope::Diary,
        Scope::Reviews,
        Scope::Lists,
        Scope::Watchlist,
        Scope::Stats,
    ];
}

/// Who may see a section: everyone (guests included), the owner and their mutual matches, or
/// the owner only. Ordered from the most open to the strictest, so `max` is the stricter.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, ToSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum PrivacyLevel {
    Public,
    MatchesOnly,
    Private,
}

impl PrivacyLevel {
    /// The value of `identity.privacy_level`.
    pub(crate) fn as_db(self) -> &'static str {
        match self {
            PrivacyLevel::Public => "public",
            PrivacyLevel::MatchesOnly => "matches_only",
            PrivacyLevel::Private => "private",
        }
    }

    /// From `identity.privacy_level`; the enum allows nothing else, and anything unexpected is
    /// read as the strictest level (fails closed).
    pub(crate) fn from_db(value: &str) -> Self {
        match value {
            "public" => PrivacyLevel::Public,
            "matches_only" => PrivacyLevel::MatchesOnly,
            _ => PrivacyLevel::Private,
        }
    }
}

/// Cheap to clone; get it with `IdentityService::policy()`.
#[derive(Clone)]
pub struct AccessPolicy {
    db: PgPool,
    clock: Arc<dyn Clock>,
}

fn is_staff(viewer: Option<&Actor>) -> bool {
    viewer.is_some_and(|actor| actor.role >= Role::Moderator)
}

impl AccessPolicy {
    pub(crate) fn new(db: PgPool, clock: Arc<dyn Clock>) -> Self {
        Self { db, clock }
    }

    /// Ok, or `NotFound` when `viewer` may not see `owner`'s content in `scope`.
    pub async fn ensure_can_view(
        &self,
        viewer: Option<&Actor>,
        owner: UserId,
        scope: Scope,
    ) -> Result<(), AppError> {
        if self
            .visible_owners(viewer, &[owner], scope)
            .await?
            .contains(&owner)
        {
            Ok(())
        } else {
            Err(AppError::NotFound)
        }
    }

    /// The subset of `owners` whose content in `scope` `viewer` may see (lists and feeds).
    pub async fn visible_owners(
        &self,
        viewer: Option<&Actor>,
        owners: &[UserId],
        _scope: Scope,
    ) -> Result<HashSet<UserId>, AppError> {
        if owners.is_empty() {
            return Ok(HashSet::new());
        }
        let ids: Vec<Uuid> = owners.iter().map(|owner| owner.0).collect();
        let mut conn = self.db.acquire().await?;
        let viewer_id = viewer.map(|actor| actor.id.0);
        let states =
            suspensions::owners_state(&mut conn, &ids, viewer_id, self.clock.now()).await?;
        let staff = is_staff(viewer);
        Ok(states
            .into_iter()
            .filter(|(id, suspended, blocked)| {
                // 1. own content; 2. staff see everything; 3. a block hides; 4. suspended users
                // are hidden.
                viewer_id == Some(*id) || staff || !(*suspended || *blocked)
            })
            .map(|(id, _, _)| UserId(id))
            .collect())
    }

    /// Blocked in either direction.
    pub async fn is_blocked(&self, a: UserId, b: UserId) -> Result<bool, AppError> {
        let mut conn = self.db.acquire().await?;
        Ok(blocks::exists_between(&mut conn, a.0, b.0).await?)
    }

    /// `NotFound` when blocked in either direction (DMs, invites, room joins, match requests).
    pub async fn ensure_not_blocked(&self, a: UserId, b: UserId) -> Result<(), AppError> {
        if self.is_blocked(a, b).await? {
            Err(AppError::NotFound)
        } else {
            Ok(())
        }
    }

    /// Everyone `user` blocked or is blocked by, to filter lists in the caller's own SQL.
    pub async fn blocked_with(&self, user: UserId) -> Result<HashSet<UserId>, AppError> {
        let mut conn = self.db.acquire().await?;
        Ok(blocks::blocked_with(&mut conn, user.0)
            .await?
            .into_iter()
            .map(UserId)
            .collect())
    }

    pub async fn is_suspended(&self, user: UserId) -> Result<bool, AppError> {
        let mut conn = self.db.acquire().await?;
        Ok(suspensions::is_active(&mut conn, user.0, self.clock.now()).await?)
    }

    /// Every user suspended now (FR-02.10). For aggregates that must leave suspended users
    /// out without a check per user, such as a film's average rating (FR-08.7): the caller
    /// excludes the set in its own query. It grows with moderation actions, not with a
    /// feature's users.
    pub async fn suspended_now(&self) -> Result<HashSet<UserId>, AppError> {
        let mut conn = self.db.acquire().await?;
        Ok(suspensions::active_users(&mut conn, self.clock.now())
            .await?
            .into_iter()
            .map(UserId)
            .collect())
    }

    /// Users who turned off "Use my ratings for film twins" (FR-02.12): recommender leaves them
    /// out of everyone else's twins, suggestions and shared favorites, and still computes their
    /// own (one-way).
    pub async fn twin_opt_outs(&self) -> Result<HashSet<UserId>, AppError> {
        let mut conn = self.db.acquire().await?;
        Ok(privacy::twin_opt_outs(&mut conn)
            .await?
            .into_iter()
            .map(UserId)
            .collect())
    }
}
