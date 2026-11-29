//! Implementations of one area's port by another area in the same layer. Such areas cannot
//! depend on each other, so the adapter lives here, where every area is visible.

use async_trait::async_trait;
use kernel::{Actor, AppError, UserId};
use moderation::{ContentKind, ContentRef, ContentSnapshot, ContentSource, ModerationService};
use profile::{AboutSource, ListSource, ProfileText, ReviewSource, TextScreen};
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
