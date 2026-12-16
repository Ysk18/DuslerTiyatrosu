//! The caller's privacy settings (FR-02.3, FR-02.12, UC-02.1). [`crate::AccessPolicy`] applies
//! them; this file reads and changes them.

use kernel::{Actor, AppError};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::IdentityService;
use crate::{PrivacyLevel, Scope, rate_limit::Rule, store::privacy};

/// Who may see the profile and each of its sections, and whether the user's ratings make them
/// visible to others as a film twin. The stricter of a section's level and `profile` applies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
pub struct PrivacySettings {
    /// The whole profile (the lobby).
    pub profile: PrivacyLevel,
    pub diary: PrivacyLevel,
    pub reviews: PrivacyLevel,
    pub lists: PrivacyLevel,
    pub watchlist: PrivacyLevel,
    /// The yearly statistics.
    pub stats: PrivacyLevel,
    /// "Use my ratings for film twins" (FR-02.12). Off: the user is missing from other users'
    /// twin lists, match suggestions and shared favorites, and still gets their own.
    pub use_ratings_for_twins: bool,
}

impl PrivacySettings {
    /// Every level `public`, ratings used for film twins: a new account (FR-02.3).
    pub const DEFAULT: Self = Self {
        profile: PrivacyLevel::Public,
        diary: PrivacyLevel::Public,
        reviews: PrivacyLevel::Public,
        lists: PrivacyLevel::Public,
        watchlist: PrivacyLevel::Public,
        stats: PrivacyLevel::Public,
        use_ratings_for_twins: true,
    };

    /// The level stored for `scope` (before the profile's level is applied).
    pub fn level(&self, scope: Scope) -> PrivacyLevel {
        match scope {
            Scope::Profile => self.profile,
            Scope::Diary => self.diary,
            Scope::Reviews => self.reviews,
            Scope::Lists => self.lists,
            Scope::Watchlist => self.watchlist,
            Scope::Stats => self.stats,
        }
    }
}

impl Default for PrivacySettings {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl From<privacy::PrivacyRow> for PrivacySettings {
    fn from(row: privacy::PrivacyRow) -> Self {
        Self {
            profile: PrivacyLevel::from_db(&row.profile),
            diary: PrivacyLevel::from_db(&row.diary),
            reviews: PrivacyLevel::from_db(&row.reviews),
            lists: PrivacyLevel::from_db(&row.lists),
            watchlist: PrivacyLevel::from_db(&row.watchlist),
            stats: PrivacyLevel::from_db(&row.stats),
            use_ratings_for_twins: row.use_ratings_for_twins,
        }
    }
}

/// A change of privacy settings: only the fields given change.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PrivacyChange {
    pub profile: Option<PrivacyLevel>,
    pub diary: Option<PrivacyLevel>,
    pub reviews: Option<PrivacyLevel>,
    pub lists: Option<PrivacyLevel>,
    pub watchlist: Option<PrivacyLevel>,
    pub stats: Option<PrivacyLevel>,
    pub use_ratings_for_twins: Option<bool>,
}

/// Who the privacy preview pretends to be (BG-ID-06, W-PRIVACY-01, M-PRIVACY-02).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum PreviewViewer {
    /// Not logged in.
    Visitor,
    /// Logged in, not a mutual match, no block either way.
    LoggedIn,
    /// A mutual match (film twins approved both ways), no block.
    Match,
}

/// What that viewer would see of the caller's cinema now. `profile: false` means the whole cinema
/// answers "not found" (every section is then `false` too).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
pub struct PrivacyPreview {
    pub viewer: PreviewViewer,
    /// The lobby: name, photo, bio, favorites.
    pub profile: bool,
    pub diary: bool,
    pub reviews: bool,
    pub lists: bool,
    pub watchlist: bool,
    pub stats: bool,
}

impl IdentityService {
    /// What `viewer` would see of the actor's cinema under their current settings (BG-ID-06),
    /// from the same rule `AccessPolicy` applies. Only the actor's own settings are read.
    pub async fn privacy_preview(
        &self,
        actor: &Actor,
        viewer: PreviewViewer,
    ) -> Result<PrivacyPreview, AppError> {
        // Contract placeholder (BG-ID-06): the rule comes with the logic.
        let _ = actor;
        Ok(PrivacyPreview {
            viewer,
            profile: true,
            diary: true,
            reviews: true,
            lists: true,
            watchlist: true,
            stats: true,
        })
    }

    /// The actor's privacy settings; the defaults until the first change.
    pub async fn privacy(&self, actor: &Actor) -> Result<PrivacySettings, AppError> {
        let mut conn = self.inner.db.acquire().await?;
        Ok(privacy::find(&mut conn, actor.id.0)
            .await?
            .map(PrivacySettings::from)
            .unwrap_or_default())
    }

    /// Changes the given fields and returns all settings. They apply from the next request
    /// (`AccessPolicy` reads them every time). At most 60 changes an hour per user.
    pub async fn change_privacy(
        &self,
        actor: &Actor,
        change: PrivacyChange,
    ) -> Result<PrivacySettings, AppError> {
        self.inner
            .limits
            .check(Rule::PrivacyChangePerUser, &actor.id.to_string())?;
        let db_level = |level: Option<PrivacyLevel>| level.map(PrivacyLevel::as_db);
        let change = privacy::Change {
            profile: db_level(change.profile),
            diary: db_level(change.diary),
            reviews: db_level(change.reviews),
            lists: db_level(change.lists),
            watchlist: db_level(change.watchlist),
            stats: db_level(change.stats),
            use_ratings_for_twins: change.use_ratings_for_twins,
        };
        let mut conn = self.inner.db.acquire().await?;
        Ok(privacy::upsert(&mut conn, actor.id.0, &change, self.now())
            .await?
            .into())
    }
}
