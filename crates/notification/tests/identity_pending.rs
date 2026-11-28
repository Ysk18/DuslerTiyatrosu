//! Notification rules that need identity's blocks, which are not on `develop` yet
//! (authz-policy: `AccessPolicy::is_blocked` and `blocked_with` answer "not blocked" today).
//! Each test names the requirement: remove the `#[ignore]`, write the body and keep the name.

#[test]
#[ignore = "needs identity's AccessPolicy (authz-policy)"]
fn a_blocked_user_causes_no_notification() {
    // FR-12.5: a match request and a private message from a user the recipient blocked, or who
    // blocked the recipient, create nothing (`handle_event` asks `policy.is_blocked`).
    todo!()
}

#[test]
#[ignore = "needs identity's AccessPolicy (authz-policy)"]
fn a_block_hides_the_notifications_its_users_caused_before() {
    // FR-12.5: after the block, `list` and `unread` leave them out (`policy.blocked_with`), and
    // `mark_read` on one of them is `NotFound`.
    todo!()
}
