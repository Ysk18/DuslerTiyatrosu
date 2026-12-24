//! `AccessPolicy`: the single implementation of block, privacy and suspension rules (identity
//! auth spec §11.2, ADR 0013). Hidden content answers `NotFound`, never `Forbidden`.
//!
//! Rules (authz-policy; `tests/policy_table.rs` checks every combination):
//! 1. the owner always sees their own content;
//! 2. staff (Moderator, Admin) see every existing user's content **only in the moderation and
//!    admin tools**, through [`AccessPolicy::ensure_can_view_in_tools`]; browsing the site they
//!    follow rules 3–5 like anyone (FR-02.4);
//! 3. a suspended owner is hidden (FR-02.10);
//! 4. a block in either direction hides (FR-02.6);
//! 5. the stricter of the section's level and the profile's level applies: `public` everyone,
//!    guests included; `matches_only` the mutual matches ([`crate::RelationshipLookup`], fails
//!    closed until bound); `private` nobody else (FR-02.4).

use std::{collections::HashSet, sync::Arc};

use kernel::{Actor, AppError, Role, UserId};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    config::Clock,
    domain::{Access, access, effective_level},
    service::Relationships,
    store::{blocks, policy, privacy, suspensions},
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
    /// The column of `identity.privacy_settings` that holds this section's level.
    fn column(self) -> &'static str {
        match self {
            Scope::Profile => "profile",
            Scope::Diary => "diary",
            Scope::Reviews => "reviews",
            Scope::Lists => "lists",
            Scope::Watchlist => "watchlist",
            Scope::Stats => "stats",
        }
    }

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
    relationships: Relationships,
}

fn is_staff(viewer: Option<&Actor>) -> bool {
    viewer.is_some_and(|actor| actor.role >= Role::Moderator)
}

impl AccessPolicy {
    pub(crate) fn new(db: PgPool, clock: Arc<dyn Clock>, relationships: Relationships) -> Self {
        Self {
            db,
            clock,
            relationships,
        }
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

    /// For the moderation and admin tools only (the queue, moderation's content sources, admin
    /// screens; FR-02.4): staff see the content of every verified user whatever the privacy
    /// level, block or suspension; anyone else gets exactly [`Self::ensure_can_view`]. `NotFound`
    /// for an unknown or unverified owner. Never call it where staff browse the site like other
    /// users. Moderation's sources take their snapshot when a report is filed, but a staff
    /// member's own report asks as a user (SR-19): staff cannot report content hidden from them
    /// while browsing.
    pub async fn ensure_can_view_in_tools(
        &self,
        viewer: &Actor,
        owner: UserId,
        scope: Scope,
    ) -> Result<(), AppError> {
        if !is_staff(Some(viewer)) {
            return self.ensure_can_view(Some(viewer), owner, scope).await;
        }
        let mut conn = self.db.acquire().await?;
        if policy::exists(&mut conn, owner.0).await? {
            Ok(())
        } else {
            Err(AppError::NotFound)
        }
    }

    /// The subset of `owners` whose content in `scope` `viewer` may see (lists and feeds).
    /// Unknown ids are left out. One query, plus one match lookup for the `matches_only` owners.
    pub async fn visible_owners(
        &self,
        viewer: Option<&Actor>,
        owners: &[UserId],
        scope: Scope,
    ) -> Result<HashSet<UserId>, AppError> {
        if owners.is_empty() {
            return Ok(HashSet::new());
        }
        let ids: Vec<Uuid> = owners.iter().map(|owner| owner.0).collect();
        let viewer_id = viewer.map(|actor| actor.id);
        let facts = {
            let mut conn = self.db.acquire().await?;
            policy::owner_facts(
                &mut conn,
                &ids,
                viewer_id.map(|id| id.0),
                scope.column(),
                self.clock.now(),
            )
            .await?
        };
        let mut visible = HashSet::new();
        let mut if_matched = Vec::new();
        for owner in facts {
            let id = UserId(owner.id);
            let level = effective_level(
                PrivacyLevel::from_db(&owner.section),
                PrivacyLevel::from_db(&owner.profile),
            );
            match access(
                viewer_id == Some(id),
                owner.suspended,
                owner.blocked,
                level,
                viewer_id.is_none(),
            ) {
                Access::Visible => {
                    visible.insert(id);
                }
                Access::Hidden => {}
                Access::IfMatched => if_matched.push(id),
            }
        }
        if let (Some(viewer), false) = (viewer_id, if_matched.is_empty()) {
            // Fails closed: without a bound lookup nobody is matched.
            if let Some(lookup) = self.relationships.get() {
                let matched = lookup.matched_among(viewer, &if_matched).await?;
                visible.extend(if_matched.into_iter().filter(|id| matched.contains(id)));
            }
        }
        Ok(visible)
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

    /// Only the users `user` blocked, never who blocked them: for showing `user` their own
    /// choice, such as chat's collapsed messages for room staff (SR-16). Never use it to show
    /// anyone else whether they were blocked (SEC-WEB-05); filter with [`Self::blocked_with`].
    pub async fn blocks_of(&self, user: UserId) -> Result<HashSet<UserId>, AppError> {
        let mut conn = self.db.acquire().await?;
        Ok(blocks::blocks_of(&mut conn, user.0)
            .await?
            .into_iter()
            .map(UserId)
            .collect())
    }

    pub async fn is_suspended(&self, user: UserId) -> Result<bool, AppError> {
        let mut conn = self.db.acquire().await?;
        Ok(suspensions::is_active(&mut conn, user.0, self.clock.now()).await?)
    }

    /// Which of `users` are suspended now, read on the caller's connection: for an area that
    /// holds a transaction or a row lock, like [`crate::VerificationService::is_verified_on`].
    /// Chat leaves them out of a room's succession (SR-42). Callers pass one room's members at
    /// most.
    pub async fn suspended_among_on(
        &self,
        conn: &mut sqlx::PgConnection,
        users: &[UserId],
    ) -> Result<HashSet<UserId>, AppError> {
        if users.is_empty() {
            return Ok(HashSet::new());
        }
        let ids: Vec<Uuid> = users.iter().map(|user| user.0).collect();
        Ok(suspensions::active_among(conn, &ids, self.clock.now())
            .await?
            .into_iter()
            .map(UserId)
            .collect())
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
