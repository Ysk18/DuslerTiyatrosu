//! Who a user may see in the matching screens (FR-09.6, FR-02.12; decision of 2026-11-29 on #104).
//!
//! Blocks hide two users from each other everywhere. Turning off "Use my ratings for film twins"
//! stops discovery only: the user leaves other users' twin lists and twin details and gets no
//! new match requests, but their existing requests and matches stay, so a private conversation
//! that already started goes on (FR-09.5). Suspension is checked separately, by the policy.

use std::collections::HashSet;

use kernel::UserId;

/// Where a user would appear to the viewer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Listing {
    /// Finding someone new: the twin list, a twin's detail, a new match request.
    Discovery,
    /// Something the two users already have: a request either way, a match.
    Existing,
}

/// The users `viewer` must not see in `listing`, from the users blocked with the viewer (either
/// direction) and the users who opted out of film twins. The viewer never hides themselves: their
/// own opt-out does not take their own list away.
pub fn hidden(
    listing: Listing,
    viewer: UserId,
    blocked: HashSet<UserId>,
    opted_out: HashSet<UserId>,
) -> HashSet<UserId> {
    // Placeholder with the behaviour before the decision; replaced in the next commit.
    let _ = listing;
    let mut hidden = blocked;
    hidden.extend(opted_out);
    hidden.remove(&viewer);
    hidden
}

#[cfg(test)]
mod tests {
    use super::*;

    fn user(n: u128) -> UserId {
        UserId(uuid::Uuid::from_u128(n))
    }

    fn set(ids: &[u128]) -> HashSet<UserId> {
        ids.iter().copied().map(user).collect()
    }

    #[test]
    fn discovery_hides_blocked_and_opted_out_users() {
        let hidden = hidden(Listing::Discovery, user(1), set(&[2]), set(&[3]));
        assert_eq!(hidden, set(&[2, 3]));
    }

    #[test]
    fn existing_requests_and_matches_hide_only_blocked_users() {
        let hidden = hidden(Listing::Existing, user(1), set(&[2]), set(&[3]));
        assert_eq!(hidden, set(&[2]));
    }

    #[test]
    fn a_blocked_user_who_also_opted_out_stays_hidden_from_existing_ones() {
        let hidden = hidden(Listing::Existing, user(1), set(&[2]), set(&[2, 3]));
        assert_eq!(hidden, set(&[2]));
    }

    #[test]
    fn the_viewers_own_opt_out_hides_nobody_from_them() {
        for listing in [Listing::Discovery, Listing::Existing] {
            assert!(hidden(listing, user(1), set(&[]), set(&[1])).is_empty());
        }
    }
}
