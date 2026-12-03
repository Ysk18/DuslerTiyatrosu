//! Film twins and matches (FR-09.2, FR-09.4, FR-09.5).
//!
//! Requests work like follow requests on Instagram: wherever a user appears to another, the
//! viewer sees where they stand ([`Relation`]) and can answer from there.
//!
//! **Not yet enforced: blocking and suspension (FR-09.6).** identity's access policy
//! (`AccessPolicy`, `is_blocked` / `blocked_with`, `is_suspended`) is real since authz-policy;
//! this service does not hold identity yet (#94). Then every use case here hides blocked users
//! (as `NotFound`, never `Forbidden`) and `twins` filters them out, with a test for each rule.

use std::collections::{HashMap, HashSet};

use async_trait::async_trait;
use identity::RelationshipLookup;
use kernel::{Actor, AppError, DomainEvent, UserId};
use sqlx::PgPool;

use super::RecommenderService;
use crate::domain::relation::{Relation, relation};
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
    /// The actor's "Find your film twin" list, best match first (FR-09.2), computed from the
    /// taste model in memory when asked (`TwinIndex`); a new rating changes it at once. Empty
    /// before the first model or while the actor has too few ratings.
    pub async fn twins(&self, actor: &Actor) -> Result<Vec<Twin>, AppError> {
        self.ensure_engine().await?;
        // FR-09.6: blocked and suspended users are skipped here once identity's policy lands.
        Ok(self.twins_from_index(actor.id, |_| false))
    }

    /// Sends a match request to `target` (FR-09.4).
    ///
    /// Design decisions: anyone may ask anyone, not only the users on their twin list. If
    /// `target` already asked the actor, both want the match, so it is created at once. A
    /// request the target declined can be sent again after `DECLINED_REQUEST_RETRY_DAYS`;
    /// before that the answer is "already sent", so it never says it was declined. A new
    /// pending request publishes `MatchRequested` (for the notification).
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
            store::Requested::Pending => {
                self.events.publish(DomainEvent::MatchRequested {
                    requester: actor.id,
                    target,
                });
                Ok(MatchRequestOutcome::Requested)
            }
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

    /// Withdraws the actor's request to `target` ("Withdraw" on a sent request). A pending
    /// request is deleted and does not count as declined. If `target` had already declined it,
    /// the answer is the same (the decline stays hidden) and the waiting time still applies.
    /// `NotFound` when the actor never asked `target`.
    pub async fn withdraw_request(&self, actor: &Actor, target: UserId) -> Result<(), AppError> {
        match store::withdraw_request(&self.db, actor.id, target).await? {
            store::Withdrawn::Deleted | store::Withdrawn::WasDeclined => Ok(()),
            store::Withdrawn::NoRequest => Err(AppError::NotFound),
        }
    }

    /// Where the actor stands with each of `others`, for the buttons next to every listed user
    /// (twin list, profile). Users the actor has nothing with are [`Relation::None`].
    pub async fn relations(
        &self,
        actor: &Actor,
        others: &[UserId],
    ) -> Result<HashMap<UserId, Relation>, AppError> {
        let stored = store::pair_states(&self.db, actor.id, others).await?;
        Ok(stored
            .into_iter()
            .map(|p| (p.other, relation(p.matched, p.sent, p.received)))
            .collect())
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

    async fn matched_among(
        &self,
        user: UserId,
        others: &[UserId],
    ) -> Result<HashSet<UserId>, AppError> {
        self.match_lookup().matched_among(user, others).await
    }
}

/// The match lookup identity's `matches_only` privacy level uses (spec §11.2), bound in
/// `services/api/src/state.rs` with `IdentityService::bind_relationships`. It holds only the
/// pool: identity keeps it for the app's lifetime, so holding the service (which will hold
/// identity, #94) would make a reference cycle (`services/api/tests/state_drop.rs`).
#[derive(Clone)]
pub struct MatchLookup {
    db: PgPool,
}

impl RecommenderService {
    /// The lookup for `IdentityService::bind_relationships`.
    pub fn match_lookup(&self) -> MatchLookup {
        MatchLookup {
            db: self.db.clone(),
        }
    }
}

#[async_trait]
impl RelationshipLookup for MatchLookup {
    async fn are_matched(&self, a: UserId, b: UserId) -> Result<bool, AppError> {
        Ok(store::are_matched(&self.db, a, b).await?)
    }

    /// One query for every user of a list (`AccessPolicy::visible_owners`).
    async fn matched_among(
        &self,
        user: UserId,
        others: &[UserId],
    ) -> Result<HashSet<UserId>, AppError> {
        if others.is_empty() {
            return Ok(HashSet::new());
        }
        Ok(store::matched_among(&self.db, user, others)
            .await?
            .into_iter()
            .collect())
    }
}
