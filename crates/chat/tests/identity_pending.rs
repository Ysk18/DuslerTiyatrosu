//! Chat rules that need identity, which is not on `develop` yet (design D1). Each test names
//! the requirement and turns on with the identity part it waits for: remove the `#[ignore]`,
//! write the body and keep the name.

#[test]
#[ignore = "needs identity in ChatService (#100/#135): AccessPolicy blocks exist since authz-policy"]
fn messages_of_a_blocked_user_are_missing_from_the_history() {
    // FR-11.9: in both directions of a block; the unread counters skip them too.
    todo!()
}

#[test]
#[ignore = "needs identity in ChatService (#100/#135): AccessPolicy blocks exist since authz-policy"]
fn a_conversation_is_hidden_from_both_users_while_a_block_exists() {
    // FR-11.12: no new message either way; the conversation is missing from my_rooms.
    todo!()
}

#[test]
#[ignore = "needs identity in ChatService (#100/#135): AccessPolicy blocks exist since authz-policy"]
fn a_message_from_a_blocked_user_is_not_delivered_live() {
    // FR-02.6, FR-11.13: the frame is not sent to a member who blocked the author.
    todo!()
}

#[test]
#[ignore = "needs identity in ChatService (#100/#135): suspensions exist since authz-policy"]
fn a_suspended_users_messages_are_hidden() {
    // FR-02.10: hidden from everyone except Moderators and Admins.
    todo!()
}

#[test]
#[ignore = "needs identity's AccessPolicy (authz-policy)"]
fn a_conversation_cannot_be_opened_across_a_block() {
    // FR-11.12, FR-02.6: `open_conversation` answers `NotFound` in both directions of a block,
    // even between matched users; `ensure_not_blocked` already runs and is `Ok` until then.
    todo!()
}
