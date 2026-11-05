use async_trait::async_trait;
use kernel::{AppError, UserId};

/// Answers "are these two users matched?" for the *matches only* privacy level.
///
/// Matches belong to `recommender`, which sits above `identity` in the dependency graph, so
/// `identity` cannot call it directly. `recommender` implements this trait and `services/api`
/// hands the implementation to `identity` (dependency inversion).
#[async_trait]
pub trait RelationshipLookup: Send + Sync {
    async fn are_matched(&self, a: UserId, b: UserId) -> Result<bool, AppError>;
}
