//! Where two users stand with each other, as one user sees it (FR-09.4).
//!
//! Every place a user appears to another (the twin list, later the profile page) shows this
//! state with its button, the way follow requests work on Instagram: the other user does not have
//! to open a separate page to see that someone asked them.
//!
//! Design decision: a declined request is never shown to the user who sent it. For
//! `DECLINED_REQUEST_RETRY_DAYS` they keep seeing "request sent", and after that they can send a
//! new one. Declining therefore tells nobody anything.

/// One user's view of their relation to another user.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Relation {
    /// Nothing between them: "Send request".
    None,
    /// The viewer asked and has no answer they can see: "Request sent", "Withdraw".
    RequestSent,
    /// The other user asked the viewer: "Accept", "Decline".
    RequestReceived,
    /// They are matched: "Message" (FR-09.5).
    Matched,
}

/// A stored match request seen from the viewer's side.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestState {
    /// Waiting for an answer.
    Pending,
    /// Declined less than `DECLINED_REQUEST_RETRY_DAYS` ago.
    DeclinedRecently,
    /// Declined at least `DECLINED_REQUEST_RETRY_DAYS` ago: it may be sent again.
    DeclinedLongAgo,
}

/// The viewer's relation from what is stored between the two users: whether they are matched,
/// the viewer's request to the other (`sent`) and the other's request to the viewer (`received`).
pub fn relation(
    matched: bool,
    sent: Option<RequestState>,
    received: Option<RequestState>,
) -> Relation {
    if matched {
        return Relation::Matched;
    }
    if received == Some(RequestState::Pending) {
        return Relation::RequestReceived;
    }
    match sent {
        Some(RequestState::Pending | RequestState::DeclinedRecently) => Relation::RequestSent,
        // A request the viewer declined themself does not stop them from asking.
        Some(RequestState::DeclinedLongAgo) | None => Relation::None,
    }
}

#[cfg(test)]
mod tests {
    use super::RequestState::{DeclinedLongAgo, DeclinedRecently, Pending};
    use super::*;

    #[test]
    fn a_match_wins_over_everything_else() {
        assert_eq!(
            relation(true, Some(Pending), Some(Pending)),
            Relation::Matched
        );
    }

    #[test]
    fn a_request_to_the_viewer_shows_as_received() {
        assert_eq!(
            relation(false, None, Some(Pending)),
            Relation::RequestReceived
        );
        // The viewer's own request was declined, then the other user asked: they can accept.
        assert_eq!(
            relation(false, Some(DeclinedRecently), Some(Pending)),
            Relation::RequestReceived
        );
    }

    /// Design decision: the sender is not told that their request was declined.
    #[test]
    fn a_recently_declined_request_still_shows_as_sent() {
        assert_eq!(relation(false, Some(Pending), None), Relation::RequestSent);
        assert_eq!(
            relation(false, Some(DeclinedRecently), None),
            Relation::RequestSent
        );
    }

    #[test]
    fn after_the_waiting_time_the_sender_may_ask_again() {
        assert_eq!(relation(false, Some(DeclinedLongAgo), None), Relation::None);
    }

    /// Declining someone does not stop the decliner from asking them later.
    #[test]
    fn a_request_the_viewer_declined_leaves_them_free_to_ask() {
        assert_eq!(
            relation(false, None, Some(DeclinedRecently)),
            Relation::None
        );
        assert_eq!(relation(false, None, None), Relation::None);
    }
}
