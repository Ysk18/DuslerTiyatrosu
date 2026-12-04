use std::collections::HashSet;

use async_trait::async_trait;
use kernel::{AppError, UserId};

/// Answers "are these two users matched?" for the *matches only* privacy level.
///
/// Matches belong to `recommender`, which sits above `identity` in the dependency graph, so
/// `identity` cannot call it directly. `recommender` implements this trait and `services/api`
/// hands the implementation to `identity` (dependency inversion) with
/// [`crate::IdentityService::bind_relationships`]. Until then `matches_only` behaves like
/// `private` (fails closed).
#[async_trait]
pub trait RelationshipLookup: Send + Sync {
    async fn are_matched(&self, a: UserId, b: UserId) -> Result<bool, AppError>;

    /// Which of `others` are matched with `user`, for lists (`AccessPolicy::visible_owners`).
    /// The default asks [`Self::are_matched`] for each; an implementation may answer in one
    /// query.
    async fn matched_among(
        &self,
        user: UserId,
        others: &[UserId],
    ) -> Result<HashSet<UserId>, AppError> {
        let mut matched = HashSet::new();
        for other in others {
            if self.are_matched(user, *other).await? {
                matched.insert(*other);
            }
        }
        Ok(matched)
    }
}
