//! The content filter that profile texts, reviews and list texts pass before they are stored
//! (FR-07.3, FR-07.7, FR-08.3, FR-15.1).
//!
//! `profile` and `moderation` are in the same layer, so neither can depend on the other.
//! `profile` declares the port it needs here, and `services/api` implements it with the
//! moderation service (moderation contract, K1; ADR 0017).

use async_trait::async_trait;
use kernel::{AppError, UserId};
use uuid::Uuid;

/// Profile content that is screened before it is stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileText {
    /// The display name or bio of this user.
    Profile(UserId),
    /// A diary review, by its id. Create the id before screening a new review.
    Review(Uuid),
    /// A custom list's title or description, by the list's id. Create the id before screening a
    /// new list.
    List(Uuid),
}

#[async_trait]
pub trait TextScreen: Send + Sync {
    /// Checks `text` by `author` before it is stored: `Ok(())` to store it (a flagged text is
    /// also queued for the moderators), `Err(AppError::Validation(reason))` to refuse it.
    async fn screen(&self, author: UserId, target: ProfileText, text: &str)
    -> Result<(), AppError>;
}
