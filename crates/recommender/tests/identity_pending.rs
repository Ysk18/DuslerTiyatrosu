//! Skeletons of the matching rules that need identity (identity gelince).
//!
//! identity's access policy (`AccessPolicy`, `is_blocked` / `blocked_with`, suspension) and the
//! `identity.users` table are not on `develop` yet. Each test below states the rule and what it
//! protects; when identity lands, write the body (users from `identity::testing`), remove the
//! `#[ignore]` and make it pass. `cargo test -- --ignored` lists them.
//! Risks 15–21 in `docs/recommender-design-choices.md`.

/// Risk 15: deniz blocks ada while ada's request to deniz is pending. Neither can approve,
/// decline or see the request any more: every call answers `NotFound`, and no match appears.
///
/// Protects: FR-09.6, FR-02.6, FR-02.5 (hidden = not found), NFR-03, R-03.
#[test]
#[ignore = "identity gelince: needs identity's AccessPolicy (blocking)"]
fn a_block_hides_a_pending_request_from_both_sides() {
    unimplemented!("identity gelince");
}

/// Risk 16: ada and deniz are matched, then one blocks the other. The match is no longer
/// listed for either of them and `are_matched` answers `false`, so private messages stop.
/// Whether the match is deleted or only hidden is question 9 for the team.
///
/// Protects: FR-02.6, FR-09.5, NFR-03, R-03.
#[test]
#[ignore = "identity gelince: needs identity's AccessPolicy (blocking)"]
fn a_block_ends_an_existing_match() {
    unimplemented!("identity gelince");
}

/// Risk 17: a block between two job runs. The stored twin list still contains the blocked
/// user, but `twins` filters them out at read time, before the next recompute.
///
/// Protects: FR-09.6 ("neither user appears in the other's list"), NFR-03, R-03.
#[test]
#[ignore = "identity gelince: needs identity's AccessPolicy (blocking)"]
fn a_blocked_user_disappears_from_the_twin_list_before_the_next_run() {
    unimplemented!("identity gelince");
}

/// Risk 18: deniz approves ada's request at the same moment as ada blocks deniz. Whatever the
/// order, after both calls neither user sees the match and `are_matched` is `false`.
///
/// Protects: FR-09.6, FR-02.6, NFR-03, R-03.
#[test]
#[ignore = "identity gelince: needs identity's AccessPolicy (blocking)"]
fn approving_at_the_moment_of_a_block_shows_no_match() {
    unimplemented!("identity gelince");
}

/// Risk 19: a suspended user cannot send or answer requests, does not appear in anyone's twin
/// list, and requests to them answer `NotFound`.
///
/// Protects: FR-02.10, FR-02.5, NFR-03.
#[test]
#[ignore = "identity gelince: needs identity's suspension check"]
fn a_suspended_user_is_hidden_from_matching() {
    unimplemented!("identity gelince");
}

/// Risk 20: the same `UserBlocked` event delivered twice has the effect of one (handlers are
/// harmless when an event repeats).
///
/// Protects: FR-02.6, the kernel event rule.
#[test]
#[ignore = "identity gelince: needs identity to publish UserBlocked"]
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
