//! Implementations of one area's port by another area in the same layer. Such areas cannot
//! depend on each other, so the adapter lives here, where every area is visible.

use std::collections::{HashMap, HashSet};

use async_trait::async_trait;
use catalog::{CatalogService, FilmTextScreen};
use kernel::{Actor, AppError, FilmId, UserId};
use moderation::{ContentKind, ContentRef, ContentSnapshot, ContentSource, ModerationService};
use notification::{ReleaseWatchers, ReleasedFilm};
use profile::{AboutSource, ListSource, ProfileService, ProfileText, ReviewSource, TextScreen};
use recommender::{Ratings, RatingsSource};
use uuid::Uuid;

/// `profile`'s text screen, implemented by the moderation filter (moderation contract, K1).
#[derive(Clone)]
pub struct ModerationTextScreen {
    moderation: ModerationService,
}

impl ModerationTextScreen {
    pub fn new(moderation: ModerationService) -> Self {
        Self { moderation }
    }
}

#[async_trait]
impl TextScreen for ModerationTextScreen {
    async fn screen(
        &self,
        author: UserId,
        target: ProfileText,
        text: &str,
    ) -> Result<(), AppError> {
        let target = match target {
            ProfileText::Profile(user) => ContentRef {
                kind: ContentKind::User,
                id: user.0,
            },
            ProfileText::Review(id) => ContentRef {
                kind: ContentKind::Review,
                id,
            },
            ProfileText::List(id) => ContentRef {
                kind: ContentKind::List,
                id,
            },
        };
        self.moderation.screen(author, target, text).await
    }
}

/// `catalog`'s screen for upcoming films from TMDB, by the same filter (SEC-CAT-06).
impl FilmTextScreen for ModerationTextScreen {
    fn allows(&self, text: &str) -> bool {
        self.moderation.allows(text)
    }
}

/// Moderation's `ContentSource` for reviews (`ContentKind::Review`, K5), over profile's
/// [`ReviewSource`]. It only maps types: the rules are profile's.
#[derive(Clone)]
pub struct ProfileReviewSource {
    reviews: ReviewSource,
}

impl ProfileReviewSource {
    pub fn new(reviews: ReviewSource) -> Self {
        Self { reviews }
    }
}

#[async_trait]
impl ContentSource for ProfileReviewSource {
    async fn snapshot(&self, viewer: &Actor, id: Uuid) -> Result<ContentSnapshot, AppError> {
        let (author, text) = self.reviews.snapshot(viewer, id).await?;
        Ok(ContentSnapshot { author, text })
    }

    async fn remove(&self, id: Uuid) -> Result<(), AppError> {
        self.reviews.remove(id).await
    }
}

/// The recommender's `RatingsSource` over profile's ratings and diary (recommender design D10):
/// matching and recommendations read the ratings users log, and leave out every film a user
/// rated or logged. `recommender` is a layer above `profile` and could call it directly; the
/// port keeps its rule "ratings only through `RatingsSource`", and this adapter only forwards.
#[derive(Clone)]
pub struct ProfileRatingsSource {
    profile: ProfileService,
}

impl ProfileRatingsSource {
    pub fn new(profile: ProfileService) -> Self {
        Self { profile }
    }
}

#[async_trait]
impl RatingsSource for ProfileRatingsSource {
    async fn all_ratings(&self) -> Result<HashMap<UserId, Ratings>, AppError> {
        self.profile.all_ratings().await
    }

    async fn ratings_of(&self, users: &[UserId]) -> Result<HashMap<UserId, Ratings>, AppError> {
        self.profile.ratings_of(users).await
    }

    async fn watched_films(
        &self,
        users: &[UserId],
    ) -> Result<HashMap<UserId, HashSet<FilmId>>, AppError> {
        self.profile.watched_films(users).await
    }
}

/// Moderation's `ContentSource` for custom lists (`ContentKind::List`, K5), over profile's
/// [`ListSource`].
#[derive(Clone)]
pub struct ProfileListSource {
    lists: ListSource,
}

impl ProfileListSource {
    pub fn new(lists: ListSource) -> Self {
        Self { lists }
    }
}

#[async_trait]
impl ContentSource for ProfileListSource {
    async fn snapshot(&self, viewer: &Actor, id: Uuid) -> Result<ContentSnapshot, AppError> {
        let (author, text) = self.lists.snapshot(viewer, id).await?;
        Ok(ContentSnapshot { author, text })
    }

    async fn remove(&self, id: Uuid) -> Result<(), AppError> {
        self.lists.remove(id).await
    }
}

/// Moderation's `ContentSource` for a user's profile (`ContentKind::User`, K5): display name,
/// bio and photo, over profile's [`AboutSource`]. The content id is the `UserId`.
#[derive(Clone)]
pub struct ProfileAboutSource {
    profiles: AboutSource,
}

impl ProfileAboutSource {
    pub fn new(profiles: AboutSource) -> Self {
        Self { profiles }
    }
}

#[async_trait]
impl ContentSource for ProfileAboutSource {
    async fn snapshot(&self, viewer: &Actor, id: Uuid) -> Result<ContentSnapshot, AppError> {
        let (author, text) = self.profiles.snapshot(viewer, id).await?;
        Ok(ContentSnapshot { author, text })
    }

    async fn remove(&self, id: Uuid) -> Result<(), AppError> {
        self.profiles.remove(id).await
    }
}

/// Notification's [`ReleaseWatchers`] (FR-06.7): the watchlists are profile's, the title is
/// catalog's.
#[derive(Clone)]
pub struct WatchlistReleaseWatchers {
    profile: ProfileService,
    catalog: CatalogService,
}

impl WatchlistReleaseWatchers {
    pub fn new(profile: ProfileService, catalog: CatalogService) -> Self {
        Self { profile, catalog }
    }
}

#[async_trait]
impl ReleaseWatchers for WatchlistReleaseWatchers {
    async fn released(&self, film: FilmId) -> Result<Option<ReleasedFilm>, AppError> {
        let Some(summary) = self.catalog.summaries(&[film]).await?.remove(&film) else {
            return Ok(None);
        };
        let watchers = self
            .profile
            .watchers(&[film])
            .await?
            .into_iter()
            .map(|(user, _)| user)
            .collect();
        Ok(Some(ReleasedFilm {
            title: summary.title,
            watchers,
        }))
    }
}
