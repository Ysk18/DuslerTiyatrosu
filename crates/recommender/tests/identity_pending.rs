//! Skeletons of the matching rules that need identity (identity gelince).
//!
//! identity's access policy (`AccessPolicy`, `is_blocked` / `blocked_with`, suspension) and the
//! `identity.users` table are not on `develop` yet. Each test below states the rule and what it
//! protects; when identity lands, write the body (users from `identity::testing`), remove the
//! `#[ignore]` and make it pass. `cargo test -- --ignored` lists them.
//! Risks 15–23 in `docs/recommender-design-choices.md`.

/// Risk 15: deniz blocks ada while ada's request to deniz is pending. Neither can approve,
/// decline or see the request any more: every call answers `NotFound`, and no match appears.
///
/// Protects: FR-09.6, FR-02.6, FR-02.5 (hidden = not found), NFR-03, R-03.
#[test]
#[ignore = "needs identity in RecommenderService (#94): AccessPolicy blocks exist since authz-policy"]
fn a_block_hides_a_pending_request_from_both_sides() {
    unimplemented!("identity gelince");
}

/// Risk 16: ada and deniz are matched, then one blocks the other. The match is no longer
/// listed for either of them and `are_matched` answers `false`, so private messages stop.
/// Whether the match is deleted or only hidden is question 9 for the team.
///
/// Protects: FR-02.6, FR-09.5, NFR-03, R-03.
#[test]
#[ignore = "needs identity in RecommenderService (#94): AccessPolicy blocks exist since authz-policy"]
fn a_block_ends_an_existing_match() {
    unimplemented!("identity gelince");
}

/// Risk 17: a block between two job runs. The twin index still holds the blocked user, but
/// `twins` leaves them out at read time (the `skip` of `TwinIndex::twins`), before any refit.
///
/// Protects: FR-09.6 ("neither user appears in the other's list"), NFR-03, R-03.
#[test]
#[ignore = "needs identity in RecommenderService (#94): AccessPolicy blocks exist since authz-policy"]
fn a_blocked_user_disappears_from_the_twin_list_before_the_next_run() {
    unimplemented!("identity gelince");
}

/// Risk 18: deniz approves ada's request at the same moment as ada blocks deniz. Whatever the
/// order, after both calls neither user sees the match and `are_matched` is `false`.
///
/// Protects: FR-09.6, FR-02.6, NFR-03, R-03.
#[test]
#[ignore = "needs identity in RecommenderService (#94): AccessPolicy blocks exist since authz-policy"]
fn approving_at_the_moment_of_a_block_shows_no_match() {
    unimplemented!("identity gelince");
}

/// Risk 19: a suspended user cannot send or answer requests, does not appear in anyone's twin
/// list, and requests to them answer `NotFound`.
///
/// Protects: FR-02.10, FR-02.5, NFR-03.
#[test]
#[ignore = "needs identity in RecommenderService (#94): suspensions exist since authz-policy"]
fn a_suspended_user_is_hidden_from_matching() {
    unimplemented!("identity gelince");
}

/// Risk 20: the same `UserBlocked` event delivered twice has the effect of one (handlers are
/// harmless when an event repeats).
///
/// Protects: FR-02.6, the kernel event rule.
#[test]
#[ignore = "needs identity in RecommenderService (#94): identity publishes UserBlocked since authz-policy; recommender has no handler yet"]
fn a_repeated_user_blocked_event_is_harmless() {
    unimplemented!("identity gelince");
}

/// Risk 21: deleting a user removes their requests, matches and twin rows, and they vanish
/// from everyone else's lists (foreign keys to `identity.users` with `ON DELETE CASCADE`,
/// design choice 13).
///
/// Protects: NFR-12 (only needed personal data is kept), FR-09.2.
#[test]
#[ignore = "identity gelince: needs identity.users and the foreign-key migration"]
fn deleting_a_user_removes_their_matching_data() {
    unimplemented!("identity gelince");
}

/// Risk 22: a match request to a user id that does not exist is refused with `NotFound`: nothing
/// is stored and no `MatchRequested` is published. Before the foreign keys, `request_match`
/// checks the target through identity; after them, a foreign-key violation on `target_id` is
/// also mapped to `NotFound` (as profile does for unknown films). Found in the review of PR #44.
///
/// Protects: FR-09.4, FR-02.5 (hidden = not found), NFR-03.
#[test]
#[ignore = "identity gelince: needs identity.users and its user lookup"]
fn a_request_to_an_unknown_user_is_not_found() {
    unimplemented!("identity gelince");
}

/// Risk 23: ada sends a match request to deniz, who has blocked her (or whom she has blocked).
/// The answer is `NotFound`, the same as for a user who does not exist, so ada cannot tell that
/// she is blocked; nothing is stored and no `MatchRequested` is published.
///
/// Protects: FR-09.6, FR-02.6, FR-02.5, NFR-03, R-03.
#[test]
#[ignore = "needs identity in RecommenderService (#94): AccessPolicy blocks exist since authz-policy"]
fn a_request_to_a_user_who_blocked_you_is_not_found() {
    unimplemented!("identity gelince");
}
