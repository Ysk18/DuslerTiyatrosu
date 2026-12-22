//! Film twins and matches (FR-09.2, FR-09.4, FR-09.5).
//!
//! Requests work like follow requests on Instagram: wherever a user appears to another, the
//! viewer sees where they stand ([`Relation`]) and can answer from there.
//!
//! Hidden users (spec 2026-11-25, "Rules"; [`Listing`]): users blocked in either direction
//! (FR-09.6) and suspended users are left out of every list; users who opted out of film twins
//! (FR-02.12) are left out of twin lists, twin details and new requests only, and keep their
//! existing requests and matches (decision of 2026-11-29). Naming a hidden user is `NotFound`,
//! never `Forbidden`. The rules come from identity's `AccessPolicy` when the service has
//! [`RecommenderService::with_people`]; without it (engine-only crate tests) nothing is hidden.

use std::collections::{HashMap, HashSet};

use async_trait::async_trait;
use identity::{RelationshipLookup, Scope};
use kernel::{Actor, AppError, DomainEvent, UserId};
use sqlx::PgPool;

use super::RecommenderService;
use crate::domain::relation::{Relation, relation};
use crate::domain::visibility::{Listing, hidden};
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
        let hidden = self.hidden_from(actor.id, Listing::Discovery).await?;
        let twins = self.twins_from_index(actor.id, |user| hidden.contains(&user));
        // `hidden` already left out blocked and opted-out users: only suspension is left to
        // check, so the policy's block and opt-out lists are read once per list.
        let shown = self
            .not_suspended(actor, &twins.iter().map(|t| t.user).collect::<Vec<_>>())
            .await?;
        Ok(twins
            .into_iter()
            .filter(|twin| shown.contains(&twin.user))
            .collect())
    }

    /// Users `viewer` must not see in `listing` ([`hidden`]): blocked in either direction
    /// (FR-09.6) and, for discovery only, opted out of film twins (FR-02.12). The viewer's own
    /// opt-out hides nobody from them. The opt-out list is read only for discovery.
    pub(crate) async fn hidden_from(
        &self,
        viewer: UserId,
        listing: Listing,
    ) -> Result<HashSet<UserId>, AppError> {
        let Some(people) = &self.people else {
            return Ok(HashSet::new());
        };
        let policy = people.identity.policy();
        let blocked = policy.blocked_with(viewer).await?;
        let opted_out = match listing {
            Listing::Discovery => policy.twin_opt_outs().await?,
            Listing::Existing => HashSet::new(),
        };
        Ok(hidden(listing, viewer, blocked, opted_out))
    }

    /// The subset of `users` that `actor` may see in `listing`: they have an account, are not
    /// hidden ([`Self::hidden_from`]) and are not suspended. Every user when the service has no
    /// identity (engine-only crate tests).
    pub(crate) async fn visible_users(
        &self,
        actor: &Actor,
        users: &[UserId],
        listing: Listing,
    ) -> Result<HashSet<UserId>, AppError> {
        if self.people.is_none() {
            return Ok(users.iter().copied().collect());
        }
        if users.is_empty() {
            return Ok(HashSet::new());
        }
        let hidden = self.hidden_from(actor.id, listing).await?;
        let candidates: Vec<UserId> = users
            .iter()
            .copied()
            .filter(|user| !hidden.contains(user))
            .collect();
        self.not_suspended(actor, &candidates).await
    }

    /// The subset of `users` that have an account and are not suspended (policy rule 4), for
    /// lists already filtered by [`Self::hidden_from`]. Every user without identity.
    async fn not_suspended(
        &self,
        actor: &Actor,
        users: &[UserId],
    ) -> Result<HashSet<UserId>, AppError> {
        let Some(people) = &self.people else {
            return Ok(users.iter().copied().collect());
        };
        if users.is_empty() {
            return Ok(HashSet::new());
        }
        people
            .identity
            .policy()
            .visible_owners(Some(actor), users, Scope::Profile)
            .await
    }

    /// `NotFound` unless `actor` may see `user` in `listing` ([`Self::visible_users`]).
    pub(crate) async fn ensure_visible(
        &self,
        actor: &Actor,
        user: UserId,
        listing: Listing,
    ) -> Result<(), AppError> {
        if self
            .visible_users(actor, &[user], listing)
            .await?
            .contains(&user)
        {
            Ok(())
        } else {
            Err(AppError::NotFound)
        }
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
        // Before any other work (identity's limiter rules); counts every attempt.
        self.request_limit.check(&actor.id.to_string())?;
        // A random, hidden or suspended id is never stored or announced. A new request is
        // discovery: a user who opted out of film twins gets none.
        self.ensure_visible(actor, target, Listing::Discovery)
            .await?;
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
            // The decline still holds: the target is not asked again and hears nothing.
            store::Requested::Resent => Ok(MatchRequestOutcome::Requested),
        }
    }

    /// Withdraws the actor's request to `target` ("Withdraw" on a sent request). A pending
    /// request is deleted and does not count as declined. If `target` had already declined it,
    /// the answer is the same (the decline stays hidden) and the waiting time still applies:
    /// asking again shows as sent, but `target` is not asked before it is over (SEC-REC-03).
    /// `NotFound` when no request to `target` shows as sent (none, or already withdrawn). Only a
    /// deleted pending request publishes `MatchRequestWithdrawn` (after the delete), so
    /// notification takes back `target`'s notice (#136); a declined one publishes nothing: the
    /// decline already published `MatchRequestDeclined` for `target`'s own notice (BG-SOC-05).
    pub async fn withdraw_request(&self, actor: &Actor, target: UserId) -> Result<(), AppError> {
        match store::withdraw_request(&self.db, actor.id, target).await? {
            store::Withdrawn::Deleted => {
                self.events.publish(DomainEvent::MatchRequestWithdrawn {
                    requester: actor.id,
                    target,
                });
                Ok(())
            }
            store::Withdrawn::WasDeclined => Ok(()),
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

    /// Where the actor stands with `other` (the relation button on a profile, #369 review), from
    /// one bounded query, whoever `other` is: unlike the twin, request and match lists, it does
    /// not stop at a list's length. `other` must be visible to the actor like a user of an
    /// existing request or match (`Listing::Existing`): blocked, suspended, hidden or unknown is
    /// `NotFound`, so a hidden user looks like a missing one. The actor's own id is `Validation`.
    pub async fn relation(&self, actor: &Actor, other: UserId) -> Result<Relation, AppError> {
        if other == actor.id {
            return Err(AppError::Validation(
                "you have no relation with yourself".into(),
            ));
        }
        self.ensure_visible(actor, other, Listing::Existing).await?;
        Ok(self
            .relations(actor, &[other])
            .await?
            .remove(&other)
            .unwrap_or(Relation::None))
    }

    /// Users whose request to the actor waits for an answer, newest first.
    pub async fn incoming_requests(&self, actor: &Actor) -> Result<Vec<UserId>, AppError> {
        Ok(store::pending_requests_to(&self.db, actor.id).await?)
    }

    /// Approves `requester`'s pending request: the two users are matched and `MatchApproved` is
    /// published. `NotFound` when there is no pending request from them, or when they are hidden
    /// from the actor (blocked, suspended). A requester who opted out of film twins after asking
    /// can still be approved: the request already exists. Declining and withdrawing work for
    /// hidden users too: they only remove a request.
    pub async fn approve(&self, actor: &Actor, requester: UserId) -> Result<(), AppError> {
        self.ensure_visible(actor, requester, Listing::Existing)
            .await?;
        if store::approve_request(&self.db, requester, actor.id).await? {
            self.announce_match(requester, actor.id);
            Ok(())
        } else {
            Err(AppError::NotFound)
        }
    }

    /// Declines `requester`'s pending request; no match is created. `NotFound` when there is
    /// no pending request from them.
    /// Works while either user blocks the other, on purpose: it only removes a request, and a
    /// user can always get rid of a request they received (see [`Self::approve`]).
    pub async fn decline(&self, actor: &Actor, requester: UserId) -> Result<(), AppError> {
        if store::decline_request(&self.db, requester, actor.id).await? {
            // After the update: notification marks the actor's own notice read (BG-SOC-05).
            // In-process only; the requester is never told (SEC-REC-03).
            self.events.publish(DomainEvent::MatchRequestDeclined {
                requester,
                target: actor.id,
            });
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

impl MatchLookup {
    /// Whether `a` and `b` are matched or one asked the other for a match, answered or not
    /// (SR-20: moderation's reporting rule). Server-side only.
    pub async fn have_met(&self, a: UserId, b: UserId) -> Result<bool, AppError> {
        Ok(store::have_met(&self.db, a, b).await?)
    }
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
