//! Pure business rules of the notification area: plain Rust, no database, HTTP or async.
//! Design: `docs/superpowers/specs/2026-11-28-notification-backend-design.md`.

use kernel::UserId;
use serde::Serialize;
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

/// Notifications per page of the list (FR-12.4).
pub const PAGE: i64 = 20;
/// The last page a client may ask for: pages are 1 to 1000, like the other lists of the API.
pub const MAX_PAGE: u32 = 1000;
/// Notifications older than this are deleted (FR-12.8).
pub const KEEP_DAYS: i64 = 90;
/// The longest removal reason kept with a `content_removed` notice.
pub const DETAIL_MAX: usize = 1000;

/// What a notification is about (FR-12.1). The client picks the icon from it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum NotificationKind {
    MatchRequested,
    MatchApproved,
    DirectMessage,
    RoomModerator,
    RemovedFromRoom,
    ContentRemoved,
    NightCreated,
    VoteReminder,
    NightDecided,
    NightPickNeeded,
    NightLive,
    NightChanged,
    NightCancelled,
    EventChanged,
    EventCancelled,
    EventReminder,
}

impl NotificationKind {
    const ALL: [Self; 16] = [
        Self::MatchRequested,
        Self::MatchApproved,
        Self::DirectMessage,
        Self::RoomModerator,
        Self::RemovedFromRoom,
        Self::ContentRemoved,
        Self::NightCreated,
        Self::VoteReminder,
        Self::NightDecided,
        Self::NightPickNeeded,
        Self::NightLive,
        Self::NightChanged,
        Self::NightCancelled,
        Self::EventChanged,
        Self::EventCancelled,
        Self::EventReminder,
    ];

    /// The stored name; the same as the JSON value.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::MatchRequested => "match_requested",
            Self::MatchApproved => "match_approved",
            Self::DirectMessage => "direct_message",
            Self::RoomModerator => "room_moderator",
            Self::RemovedFromRoom => "removed_from_room",
            Self::ContentRemoved => "content_removed",
            Self::NightCreated => "night_created",
            Self::VoteReminder => "vote_reminder",
            Self::NightDecided => "night_decided",
            Self::NightPickNeeded => "night_pick_needed",
            Self::NightLive => "night_live",
            Self::NightChanged => "night_changed",
            Self::NightCancelled => "night_cancelled",
            Self::EventChanged => "event_changed",
            Self::EventCancelled => "event_cancelled",
            Self::EventReminder => "event_reminder",
        }
    }

    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.as_str() == name)
    }

    /// The kind of a `ScreeningNotice` and what its target is: a Movie Night for the `night_*`
    /// kinds and the vote reminder, a Film Event for the `event_*` kinds (screenings design J2).
    pub fn of_screening(notice: &str) -> Option<(Self, &'static str)> {
        let kind = Self::parse(notice)?;
        let target = match kind {
            Self::NightCreated
            | Self::VoteReminder
            | Self::NightDecided
            | Self::NightPickNeeded
            | Self::NightLive
            | Self::NightChanged
            | Self::NightCancelled => "movie_night",
            Self::EventChanged | Self::EventCancelled | Self::EventReminder => "film_event",
            _ => return None,
        };
        Some((kind, target))
    }
}

/// The content kinds a `content_removed` notice can link to (moderation's `ContentKind`).
pub const CONTENT_KINDS: [&str; 7] = [
    "user",
    "review",
    "list",
    "message",
    "room",
    "movie_night",
    "film_event",
];

/// The short text of a notification (FR-12.2), written when it is read (design B3). `actor` is
/// the current username of the user who caused it. The wording follows the hand-off's
/// `design/copy.md` (NOTIFICATIONS, #56), except where it names a room, night or event: the
/// events carry no names (design §3).
pub fn text(
    kind: NotificationKind,
    actor: Option<&str>,
    count: i32,
    target_kind: &str,
    detail: Option<&str>,
) -> String {
    let actor = actor.unwrap_or("Someone");
    match kind {
        NotificationKind::MatchRequested => format!("Match request from {actor}"),
        NotificationKind::MatchApproved => format!("{actor} accepted your match request"),
        NotificationKind::DirectMessage if count > 1 => {
            format!("{count} new messages from {actor}")
        }
        NotificationKind::DirectMessage => format!("New message from {actor}"),
        NotificationKind::RoomModerator => "You are now a moderator of a room".into(),
        NotificationKind::RemovedFromRoom => "You were removed from a room".into(),
        NotificationKind::ContentRemoved => {
            let what = match target_kind {
                "user" => "profile".to_owned(),
                other => other.replace('_', " "),
            };
            match detail {
                Some(reason) if !reason.is_empty() => {
                    format!(
                        "Your {what} was removed because it broke the community rules. {reason}"
                    )
                }
                _ => format!("Your {what} was removed because it broke the community rules."),
            }
        }
        NotificationKind::NightCreated => "A new Movie Night was planned in your room".into(),
        NotificationKind::VoteReminder => "Voting for the Movie Night closes in an hour".into(),
        NotificationKind::NightDecided => "The film for the Movie Night was chosen".into(),
        NotificationKind::NightPickNeeded => "Pick the film for your Movie Night".into(),
        NotificationKind::NightLive => "The Movie Night is starting".into(),
        NotificationKind::NightChanged => "A Movie Night you joined was changed".into(),
        NotificationKind::NightCancelled => "A Movie Night you joined was cancelled".into(),
        NotificationKind::EventChanged => "A Film Event you are going to was changed".into(),
        NotificationKind::EventCancelled => "A Film Event you are going to was cancelled".into(),
        NotificationKind::EventReminder => {
            "A Film Event you are going to starts in 24 hours".into()
        }
    }
}

/// A removal reason cut to [`DETAIL_MAX`] characters.
pub fn detail(reason: &str) -> String {
    reason.trim().chars().take(DETAIL_MAX).collect()
}

/// The user who caused a notification, with the blue tick (FR-03.4).
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct NotificationUser {
    #[schema(value_type = Uuid)]
    pub id: UserId,
    pub username: String,
    pub verified: bool,
}

/// One notification as the list and the live frames show it (FR-12.2).
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct NotificationView {
    pub id: Uuid,
    pub kind: NotificationKind,
    pub text: String,
    /// The user who caused it; none for moderation and screening notices.
    pub actor: Option<NotificationUser>,
    /// What the link opens: `user`, `conversation`, `room`, `movie_night`, `film_event`, or
    /// for `content_removed` the content kind (`review`, `list`, `message`, ...).
    pub target_kind: String,
    pub target_id: Uuid,
    /// The room it belongs to, if any.
    pub room: Option<Uuid>,
    /// How many private messages it combines (FR-12.7); 1 for every other kind.
    pub count: i32,
    pub read: bool,
    /// When it was created, or when the last message was combined into it.
    #[serde(with = "time::serde::rfc3339")]
    pub time: OffsetDateTime,
}

/// One page of the list with the unread counter (FR-12.4).
#[derive(Debug, Serialize, ToSchema)]
pub struct NotificationPage {
    pub items: Vec<NotificationView>,
    /// This page's number, from 1.
    pub page: u32,
    /// Whether a later page has more notifications.
    pub has_more: bool,
    pub unread: i64,
}

/// Whether `page` is one a client may ask for (1 to [`MAX_PAGE`]).
pub fn valid_page(page: u32) -> bool {
    (1..=MAX_PAGE).contains(&page)
}

/// The unread counter of the bell (FR-12.9).
#[derive(Debug, Serialize, ToSchema)]
pub struct UnreadCount {
    pub unread: i64,
}

/// The data of `notification.created` (a new notification) and `notification.updated` (a
/// private message combined into an unread one), sent to `Topic::User` (FR-12.3).
#[derive(Debug, Serialize, ToSchema)]
pub struct NotificationFrame {
    pub notification: NotificationView,
    pub unread: i64,
}

/// The data of `notification.read`: `id` was opened, or every notification when `null` ("Mark
/// all as read"); sent to all the user's connections so every bell follows (FR-12.9).
#[derive(Debug, Serialize, ToSchema)]
pub struct NotificationReadFrame {
    pub id: Option<Uuid>,
    pub unread: i64,
}

/// The data of `notification.deleted`: these notifications went (the user left or lost the
/// room, the room closed, or moderation removed what they link to); sent to all the user's
/// connections so the open lists drop them and every bell follows (FR-12.9).
#[derive(Debug, Serialize, ToSchema)]
pub struct NotificationDeletedFrame {
    pub ids: Vec<Uuid>,
    pub unread: i64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_are_1_to_1000() {
        assert!(!valid_page(0));
        assert!(valid_page(1));
        assert!(valid_page(1000));
        assert!(!valid_page(1001));
    }

    #[test]
    fn every_kind_reads_back_from_its_name() {
        for kind in NotificationKind::ALL {
            assert_eq!(NotificationKind::parse(kind.as_str()), Some(kind));
            assert_eq!(
                serde_json::to_value(kind).unwrap(),
                serde_json::json!(kind.as_str())
            );
        }
        assert_eq!(NotificationKind::parse("unknown"), None);
    }

    #[test]
    fn screening_notices_link_to_a_night_or_an_event() {
        assert_eq!(
            NotificationKind::of_screening("vote_reminder"),
            Some((NotificationKind::VoteReminder, "movie_night"))
        );
        assert_eq!(
            NotificationKind::of_screening("event_cancelled"),
            Some((NotificationKind::EventCancelled, "film_event"))
        );
        assert_eq!(NotificationKind::of_screening("match_requested"), None);
        assert_eq!(NotificationKind::of_screening("night_exploded"), None);
    }

    #[test]
    fn message_texts_count_the_combined_messages() {
        let one = text(
            NotificationKind::DirectMessage,
            Some("deniz"),
            1,
            "conversation",
            None,
        );
        let three = text(
            NotificationKind::DirectMessage,
            Some("deniz"),
            3,
            "conversation",
            None,
        );
        assert_eq!(one, "New message from deniz");
        assert_eq!(three, "3 new messages from deniz");
    }

    #[test]
    fn removal_texts_name_the_content_and_the_reason() {
        let night = text(
            NotificationKind::ContentRemoved,
            None,
            1,
            "movie_night",
            Some("Spam."),
        );
        let profile = text(NotificationKind::ContentRemoved, None, 1, "user", None);
        assert_eq!(
            night,
            "Your movie night was removed because it broke the community rules. Spam."
        );
        assert_eq!(
            profile,
            "Your profile was removed because it broke the community rules."
        );
    }

    #[test]
    fn a_missing_actor_reads_as_someone() {
        assert_eq!(
            text(NotificationKind::MatchRequested, None, 1, "user", None),
            "Match request from Someone"
        );
    }

    #[test]
    fn a_long_reason_is_cut() {
        assert_eq!(detail(&"x".repeat(1500)).chars().count(), DETAIL_MAX);
        assert_eq!(detail("  Spam.  "), "Spam.");
    }
}
