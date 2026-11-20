//! Implementations of one area's port by another area in the same layer. Such areas cannot
//! depend on each other, so the adapter lives here, where every area is visible.

use async_trait::async_trait;
use kernel::{AppError, UserId};
use moderation::{ContentKind, ContentRef, ModerationService};
use profile::{ProfileText, TextScreen};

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
