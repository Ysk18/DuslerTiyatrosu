//! Film twins and matches (FR-09.2, FR-09.4, FR-09.5).
//!
//! **Not yet enforced: blocking and suspension (FR-09.6).** identity's access policy
//! (`AccessPolicy`, `is_blocked` / `blocked_with`) is not on `develop` yet. When it is, every use
//! case here hides blocked users (as `NotFound`, never `Forbidden`) and `twins` filters them out,
//! with a test for each rule.

use async_trait::async_trait;
use identity::RelationshipLookup;
use kernel::{Actor, AppError, DomainEvent, UserId};

use super::RecommenderService;
use crate::store;
use crate::taste::Twin;

/// What sending a match request did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatchRequestOutcome {
    /// The request waits for the other user's answer.
    Requested,
    /// The other user had already asked: both want it, so the match was created.
    Matched,
}

impl RecommenderService {
    /// The actor's stored "Find your film twin" list, best match first (FR-09.2). Written by the
    /// recompute job; empty until it has run or while the actor has too few ratings.
    pub async fn twins(&self, actor: &Actor) -> Result<Vec<Twin>, AppError> {
        Ok(store::twins(&self.db, actor.id).await?)
    }

    /// Sends a match request to `target` (FR-09.4).
    ///
    /// Design decisions: anyone may ask anyone, not only the users on their twin list. If
    /// `target` already asked the actor, both want the match, so it is created at once. A
    /// request the target declined can never be sent again; the answer does not say it was
    /// declined.
    pub async fn request_match(
        &self,
        actor: &Actor,
        target: UserId,
    ) -> Result<MatchRequestOutcome, AppError> {
        if target == actor.id {
            return Err(AppError::Validation(
                "you cannot send a match request to yourself".into(),
            ));
        }
        match store::request_or_match(&self.db, actor.id, target).await? {
            store::Requested::Pending => Ok(MatchRequestOutcome::Requested),
            store::Requested::Matched => {
                self.announce_match(target, actor.id);
                Ok(MatchRequestOutcome::Matched)
            }
            store::Requested::AlreadyMatched => {
                Err(AppError::Conflict("you are already matched".into()))
            }
            store::Requested::AlreadySent => {
                Err(AppError::Conflict("match request already sent".into()))
            }
        }
    }

    /// Users whose request to the actor waits for an answer, newest first.
    pub async fn incoming_requests(&self, actor: &Actor) -> Result<Vec<UserId>, AppError> {
        Ok(store::pending_requests_to(&self.db, actor.id).await?)
    }

    /// Approves `requester`'s pending request: the two users are matched and `MatchApproved` is
    /// published. `NotFound` when there is no pending request from them.
    pub async fn approve(&self, actor: &Actor, requester: UserId) -> Result<(), AppError> {
        if store::approve_request(&self.db, requester, actor.id).await? {
            self.announce_match(requester, actor.id);
            Ok(())
        } else {
            Err(AppError::NotFound)
        }
    }

    /// Declines `requester`'s pending request; no match is created. `NotFound` when there is
    /// no pending request from them.
    pub async fn decline(&self, actor: &Actor, requester: UserId) -> Result<(), AppError> {
        if store::decline_request(&self.db, requester, actor.id).await? {
            Ok(())
        } else {
            Err(AppError::NotFound)
        }
    }

    /// Everyone the actor is matched with, newest match first.
    pub async fn matches(&self, actor: &Actor) -> Result<Vec<UserId>, AppError> {
        Ok(store::matches_of(&self.db, actor.id).await?)
    }

    /// Whether `a` and `b` are matched, in either order (FR-09.5: private messages).
    pub async fn are_matched(&self, a: UserId, b: UserId) -> Result<bool, AppError> {
        Ok(store::are_matched(&self.db, a, b).await?)
    }

    /// Publishes `MatchApproved`; call only after the match is committed. `a` sent the request
    /// that `b` approved (or answered with their own request).
    fn announce_match(&self, a: UserId, b: UserId) {
        self.events.publish(DomainEvent::MatchApproved { a, b });
    }
}

/// Lets `identity` check the *matches only* privacy level without depending on this crate.
#[async_trait]
impl RelationshipLookup for RecommenderService {
    async fn are_matched(&self, a: UserId, b: UserId) -> Result<bool, AppError> {
        RecommenderService::are_matched(self, a, b).await
    }
}
