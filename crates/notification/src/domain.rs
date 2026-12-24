//! Pure business rules of the notification area: plain Rust, no database, HTTP or async.
//! Design: `docs/superpowers/specs/2026-11-28-notification-backend-design.md`.

use kernel::UserId;
use serde::Serialize;
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::subjects::Subject;

/// Notifications per page of the list (FR-12.4).
pub const PAGE: i64 = 20;
/// The last page a client may ask for: pages are 1 to 1000, like the other lists of the API.
pub const MAX_PAGE: u32 = 1000;
/// Notifications older than this are deleted (FR-12.8).
pub const KEEP_DAYS: i64 = 90;
/// The longest subject phrase kept with a notice (BG-SOC-07).
pub const SUBJECT_MAX: usize = 300;
/// The longest poster path kept with a notice; TMDB's are about 35 characters.
pub const POSTER_MAX: usize = 200;
/// The longest reason kept with a `content_removed` or verification notice.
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
    /// The applicant's blue tick application was approved (FR-03.2).
    VerificationApproved,
    /// It was not approved; the Admin's note is the detail.
    VerificationRejected,
    /// The blue tick was removed; the Admin's reason is the detail (FR-04.6).
    VerificationRevoked,
    /// A film on the user's watchlist is released today (FR-06.7); its title is the detail.
    ReleaseReminder,
    /// Staff reviewed a report the user made (FR-15.8); never the decision itself.
    ReportReviewed,
    /// The owner or a room moderator marked the user's message as a spoiler (FR-11.17); links
    /// to the room.
    SpoilerMarked,
    /// The user became the owner of a room because its owner left (BG-CHAT-13); links to the
    /// room.
    RoomOwner,
}

impl NotificationKind {
    const ALL: [Self; 23] = [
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
        Self::VerificationApproved,
        Self::VerificationRejected,
        Self::VerificationRevoked,
        Self::ReleaseReminder,
        Self::ReportReviewed,
        Self::SpoilerMarked,
        Self::RoomOwner,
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
            Self::VerificationApproved => "verification_approved",
            Self::VerificationRejected => "verification_rejected",
            Self::VerificationRevoked => "verification_revoked",
            Self::ReleaseReminder => "release_reminder",
            Self::ReportReviewed => "report_reviewed",
            Self::SpoilerMarked => "spoiler_marked",
            Self::RoomOwner => "room_owner",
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

/// The short text of a notification in runs (FR-12.2), written when it is read (design B3).
/// `actor` is the current username of the user who caused it; `subject` is the stored name of
/// what it is about (BG-SOC-07), `None` for old rows and failed lookups, which read with a
/// generic text. The wording follows `design/copy.md` (NOTIFICATIONS); the strong run is the key
/// part.
pub fn parts(
    kind: NotificationKind,
    actor: Option<&str>,
    count: i32,
    target_kind: &str,
    detail: Option<&str>,
    subject: Option<&str>,
) -> Vec<NotificationTextPart> {
    let actor = actor.unwrap_or("Someone");
    let subject = subject.filter(|subject| !subject.is_empty());
    let detail = detail.filter(|detail| !detail.is_empty());
    match kind {
        NotificationKind::MatchRequested => vec![plain("Match request from "), strong(actor)],
        NotificationKind::MatchApproved => {
            vec![strong(actor), plain(" accepted your match request")]
        }
        NotificationKind::DirectMessage => {
            let messages = match count {
                ..=1 => "New message".to_owned(),
                _ => format!("{count} new messages"),
            };
            vec![strong(messages), plain(format!(" from {actor}"))]
        }
        NotificationKind::RoomModerator => vec![
            strong("You're now a room moderator"),
            plain(format!(" in {}", subject.unwrap_or("a room"))),
        ],
        NotificationKind::RoomOwner => vec![
            strong("You're now the owner"),
            plain(format!(" of {}", subject.unwrap_or("a room"))),
        ],
        NotificationKind::RemovedFromRoom => vec![
            strong("You were removed"),
            plain(format!(" from {}", subject.unwrap_or("a room"))),
        ],
        // The room moderator is not named (FR-11.17).
        NotificationKind::SpoilerMarked => {
            let mut parts = vec![strong("A room moderator marked your message as a spoiler")];
            parts.extend(subject.map(|room| plain(format!(" in {room}"))));
            parts
        }
        NotificationKind::ContentRemoved => {
            let reason = detail.map(|reason| format!(" {reason}"));
            vec![
                strong(format!(
                    "Your {} was removed",
                    removed(target_kind, subject)
                )),
                plain(format!(
                    " because it broke the community rules.{}",
                    reason.unwrap_or_default()
                )),
            ]
        }
        NotificationKind::NightCreated => vec![
            strong("New Movie Night"),
            plain(format!(" in {}", subject.unwrap_or("your room"))),
        ],
        NotificationKind::VoteReminder => {
            let mut parts = vec![strong("Voting closes in 1 hour")];
            parts.extend(subject.map(|night| plain(format!(": {night}"))));
            parts
        }
        NotificationKind::NightDecided => match subject {
            Some(film) => vec![strong(film), plain(" won the vote")],
            None => vec![strong("The film for the Movie Night was chosen")],
        },
        NotificationKind::NightPickNeeded => vec![
            strong("Pick the film"),
            plain(format!(" for {}", subject.unwrap_or("your Movie Night"))),
        ],
        NotificationKind::NightLive => {
            labelled("Starting now:", subject, "The Movie Night is starting")
        }
        NotificationKind::NightChanged => labelled(
            "Time changed:",
            subject,
            "A Movie Night you joined was changed",
        ),
        NotificationKind::NightCancelled => labelled(
            "Cancelled:",
            subject,
            "A Movie Night you joined was cancelled",
        ),
        NotificationKind::EventChanged => labelled(
            "Changed:",
            subject,
            "A Film Event you are going to was changed",
        ),
        NotificationKind::EventCancelled => labelled(
            "Cancelled:",
            subject,
            "A Film Event you are going to was cancelled",
        ),
        NotificationKind::EventReminder => labelled(
            "Tomorrow:",
            subject,
            "A Film Event you are going to starts in 24 hours",
        ),
        // The title is the detail (FR-06.7).
        NotificationKind::ReleaseReminder => labelled(
            "Today in cinemas:",
            detail,
            "A film on your watchlist is in cinemas today",
        ),
        NotificationKind::VerificationApproved => vec![strong("Your application was approved")],
        NotificationKind::VerificationRejected => {
            with_reason("Your application was not approved", detail)
        }
        NotificationKind::VerificationRevoked => with_reason("Your blue tick was removed", detail),
        // No actor and no decision (D7).
        NotificationKind::ReportReviewed => vec![
            strong("Your report was reviewed."),
            plain(" Thanks for helping keep Solaris kind."),
        ],
    }
}

/// The whole text of a notice: its parts joined.
pub fn joined(parts: &[NotificationTextPart]) -> String {
    parts.iter().map(|part| part.text.as_str()).collect()
}

fn strong(text: impl Into<String>) -> NotificationTextPart {
    NotificationTextPart {
        text: text.into(),
        strong: true,
    }
}

fn plain(text: impl Into<String>) -> NotificationTextPart {
    NotificationTextPart {
        text: text.into(),
        strong: false,
    }
}

/// `**label** name`, or the generic text as the key part without a name.
fn labelled(label: &str, name: Option<&str>, generic: &str) -> Vec<NotificationTextPart> {
    match name {
        Some(name) => vec![strong(label), plain(format!(" {name}"))],
        None => vec![strong(generic)],
    }
}

/// `text`, then the reason as its own sentence when there is one: the same words the applicant
/// reads on their status card (M-VERIFIED-04, W-VERIFIED-03).
fn with_reason(text: &str, reason: Option<&str>) -> Vec<NotificationTextPart> {
    let mut parts = vec![strong(text)];
    parts.extend(reason.map(|reason| plain(format!(". {reason}"))));
    parts
}

/// What was removed, for "Your … was removed": the content kind with the stored name.
fn removed(target_kind: &str, name: Option<&str>) -> String {
    match (target_kind, name) {
        ("user", _) => "profile".into(),
        ("review", Some(film)) => format!("review of {film}"),
        ("list", Some(title)) => format!("list {title}"),
        ("room", Some(room)) => format!("room {room}"),
        ("movie_night", Some(room)) => format!("Movie Night in {room}"),
        ("film_event", Some(room)) => format!("Film Event in {room}"),
        (other, _) => other.replace('_', " "),
    }
}

/// The phrase a new notice keeps of its subject (the `subject` column): what [`parts`] puts into
/// the text of `kind`. `None` when the kind names nothing or the name is not known.
pub fn subject(kind: NotificationKind, target_kind: &str, subject: &Subject) -> Option<String> {
    let film = subject.film.as_ref().map(|film| film.title.as_str());
    let room = subject.room.as_deref();
    let phrase = match kind {
        NotificationKind::RoomModerator
        | NotificationKind::RoomOwner
        | NotificationKind::RemovedFromRoom
        | NotificationKind::SpoilerMarked
        | NotificationKind::NightCreated => room?.to_owned(),
        NotificationKind::VoteReminder
        | NotificationKind::NightPickNeeded
        | NotificationKind::NightChanged
        | NotificationKind::NightCancelled => match (&subject.night_title, room) {
            (Some(title), _) => title.clone(),
            (None, Some(room)) => format!("Movie Night in {room}"),
            // A private conversation has no name.
            (None, None) => "your Movie Night".to_owned(),
        },
        NotificationKind::NightDecided | NotificationKind::NightLive => film?.to_owned(),
        NotificationKind::EventReminder
        | NotificationKind::EventChanged
        | NotificationKind::EventCancelled => {
            format!("{} at {}", film?, subject.venue.as_deref()?)
        }
        NotificationKind::ContentRemoved => match target_kind {
            "review" => film?.to_owned(),
            "list" => subject.list_title.clone()?,
            "room" | "movie_night" | "film_event" => room?.to_owned(),
            _ => return None,
        },
        NotificationKind::MatchRequested
        | NotificationKind::MatchApproved
        | NotificationKind::DirectMessage
        | NotificationKind::VerificationApproved
        | NotificationKind::VerificationRejected
        | NotificationKind::VerificationRevoked
        | NotificationKind::ReleaseReminder
        | NotificationKind::ReportReviewed => return None,
    };
    let phrase: String = phrase.trim().chars().take(SUBJECT_MAX).collect();
    Some(phrase).filter(|phrase| !phrase.is_empty())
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
    /// The blue tick's account type; `null` unless `verified`.
    pub account_type: Option<identity::AccountType>,
    /// `null`: no photo, or the reader may not see it; show initials. Otherwise the photo is at
    /// `GET /api/profiles/{username}/photo?v={photo_version}` (profile's lobby rule, #485).
    pub photo_version: Option<String>,
}

/// A run of the notification text; `strong` runs are the key part (bold in the apps).
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct NotificationTextPart {
    pub text: String,
    pub strong: bool,
}

/// One notification as the list and the live frames show it (FR-12.2).
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct NotificationView {
    pub id: Uuid,
    pub kind: NotificationKind,
    pub text: String,
    /// `text` in runs: their texts joined are exactly `text`.
    pub parts: Vec<NotificationTextPart>,
    /// The user who caused it; none for moderation and screening notices.
    pub actor: Option<NotificationUser>,
    /// What the link opens: `user`, `conversation`, `room`, `movie_night`, `film_event`,
    /// `verification`, `film`, `report` (the reviewed queue item: the user's own reports, never
    /// the content), or for `content_removed` the content kind (`review`, `list`, `message`,
    /// ...).
    pub target_kind: String,
    /// The target's id. A `film` target is a TMDB id, which is in `film` instead.
    pub target_id: Uuid,
    /// The film the notice names: a release reminder's (`target_kind` `film`, it opens the
    /// film's page), and, once BG-SOC-08 lands, a night's winner, an event's film or a removed
    /// review's film, for the poster.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub film: Option<i64>,
    /// TMDB image path of `film`'s poster; `null` without a film or a poster.
    pub poster_path: Option<String>,
    /// The room it belongs to, if any.
    pub room: Option<Uuid>,
    /// How many private messages it combines (FR-12.7); 1 for every other kind.
    pub count: i32,
    pub read: bool,
    /// When it was created, when the last message was combined into it, or when a later
    /// removal gave an unread `content_removed` notice its new reason.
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
/// private message combined into an unread one, or an unread removal notice that took the reason
/// of a later removal, #465), sent to `Topic::User` (FR-12.3).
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
/// room, the room closed, moderation removed what they link to, or a match request was
/// withdrawn before it was read); sent to all the user's connections so the open lists drop
/// them and every bell follows (FR-12.9).
#[derive(Debug, Serialize, ToSchema)]
pub struct NotificationDeletedFrame {
    pub ids: Vec<Uuid>,
    pub unread: i64,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The whole text of a notice, as `views` builds it.
    fn text(
        kind: NotificationKind,
        actor: Option<&str>,
        count: i32,
        target_kind: &str,
        detail: Option<&str>,
        subject: Option<&str>,
    ) -> String {
        joined(&parts(kind, actor, count, target_kind, detail, subject))
    }

    /// The target kind a notice of `kind` has (a removed review for `content_removed`).
    fn target_of(kind: NotificationKind) -> &'static str {
        match kind {
            NotificationKind::MatchRequested | NotificationKind::MatchApproved => "user",
            NotificationKind::DirectMessage => "conversation",
            NotificationKind::ContentRemoved => "review",
            NotificationKind::ReleaseReminder => "film",
            NotificationKind::ReportReviewed => "report",
            NotificationKind::VerificationApproved
            | NotificationKind::VerificationRejected
            | NotificationKind::VerificationRevoked => "verification",
            NotificationKind::RoomModerator
            | NotificationKind::RoomOwner
            | NotificationKind::RemovedFromRoom
            | NotificationKind::SpoilerMarked => "room",
            other => NotificationKind::of_screening(other.as_str()).unwrap().1,
        }
    }

    /// The text with its strong runs between `*`, with and without a stored subject.
    fn marked(kind: NotificationKind, detail: Option<&str>, subject: Option<&str>) -> String {
        parts(kind, Some("ada"), 1, target_of(kind), detail, subject)
            .iter()
            .map(|part| match part.strong {
                true => format!("*{}*", part.text),
                false => part.text.clone(),
            })
            .collect()
    }

    /// BG-SOC-07, "Which kind asks what, and its text": the texts with a stored subject.
    #[test]
    fn every_kind_names_its_subject_and_marks_the_key_part() {
        use NotificationKind::*;
        for (kind, detail, subject, expected) in [
            (MatchRequested, None, None, "Match request from *ada*"),
            (
                MatchApproved,
                None,
                None,
                "*ada* accepted your match request",
            ),
            (DirectMessage, None, None, "*New message* from ada"),
            (
                RoomModerator,
                None,
                Some("Moda Night Owls"),
                "*You're now a room moderator* in Moda Night Owls",
            ),
            (
                RoomOwner,
                None,
                Some("Moda Night Owls"),
                "*You're now the owner* of Moda Night Owls",
            ),
            (
                RemovedFromRoom,
                None,
                Some("Moda Night Owls"),
                "*You were removed* from Moda Night Owls",
            ),
            (
                SpoilerMarked,
                None,
                Some("Moda Night Owls"),
                "*A room moderator marked your message as a spoiler* in Moda Night Owls",
            ),
            (
                NightCreated,
                None,
                Some("Moda Night Owls"),
                "*New Movie Night* in Moda Night Owls",
            ),
            (
                VoteReminder,
                None,
                Some("Kaurismäki night"),
                "*Voting closes in 1 hour*: Kaurismäki night",
            ),
            (
                NightDecided,
                None,
                Some("Fallen Leaves"),
                "*Fallen Leaves* won the vote",
            ),
            (
                NightPickNeeded,
                None,
                Some("Kaurismäki night"),
                "*Pick the film* for Kaurismäki night",
            ),
            (
                NightLive,
                None,
                Some("Fallen Leaves"),
                "*Starting now:* Fallen Leaves",
            ),
            (
                NightChanged,
                None,
                Some("Kaurismäki night"),
                "*Time changed:* Kaurismäki night",
            ),
            (
                NightCancelled,
                None,
                Some("Kaurismäki night"),
                "*Cancelled:* Kaurismäki night",
            ),
            (
                EventReminder,
                None,
                Some("Aftersun at Kadıköy Sineması"),
                "*Tomorrow:* Aftersun at Kadıköy Sineması",
            ),
            (
                EventChanged,
                None,
                Some("Aftersun at Kadıköy Sineması"),
                "*Changed:* Aftersun at Kadıköy Sineması",
            ),
            (
                EventCancelled,
                None,
                Some("Aftersun at Kadıköy Sineması"),
                "*Cancelled:* Aftersun at Kadıköy Sineması",
            ),
            (
                ReleaseReminder,
                Some("Inception"),
                None,
                "*Today in cinemas:* Inception",
            ),
            (
                ContentRemoved,
                Some("Spam."),
                Some("Aftersun"),
                "*Your review of Aftersun was removed* because it broke the community rules. Spam.",
            ),
            (
                VerificationApproved,
                None,
                None,
                "*Your application was approved*",
            ),
            (
                VerificationRejected,
                Some("No link."),
                None,
                "*Your application was not approved*. No link.",
            ),
            (
                VerificationRevoked,
                Some("No link."),
                None,
                "*Your blue tick was removed*. No link.",
            ),
            (
                ReportReviewed,
                None,
                None,
                "*Your report was reviewed.* Thanks for helping keep Solaris kind.",
            ),
        ] {
            assert_eq!(marked(kind, detail, subject), expected);
        }
    }

    /// Old rows, failed lookups and empty names.
    #[test]
    fn a_missing_subject_falls_back_to_the_generic_text() {
        use NotificationKind::*;
        for (kind, expected) in [
            (RoomModerator, "*You're now a room moderator* in a room"),
            (RoomOwner, "*You're now the owner* of a room"),
            (RemovedFromRoom, "*You were removed* from a room"),
            (
                SpoilerMarked,
                "*A room moderator marked your message as a spoiler*",
            ),
            (NightCreated, "*New Movie Night* in your room"),
            (VoteReminder, "*Voting closes in 1 hour*"),
            (NightDecided, "*The film for the Movie Night was chosen*"),
            (NightPickNeeded, "*Pick the film* for your Movie Night"),
            (NightLive, "*The Movie Night is starting*"),
            (NightChanged, "*A Movie Night you joined was changed*"),
            (NightCancelled, "*A Movie Night you joined was cancelled*"),
            (
                EventReminder,
                "*A Film Event you are going to starts in 24 hours*",
            ),
            (EventChanged, "*A Film Event you are going to was changed*"),
            (
                EventCancelled,
                "*A Film Event you are going to was cancelled*",
            ),
            (
                ReleaseReminder,
                "*A film on your watchlist is in cinemas today*",
            ),
            (
                ContentRemoved,
                "*Your review was removed* because it broke the community rules.",
            ),
        ] {
            assert_eq!(marked(kind, None, None), expected);
            assert_eq!(marked(kind, None, Some("")), expected, "an empty name");
        }
    }

    #[test]
    fn every_kind_has_parts_that_join_to_its_text() {
        for kind in NotificationKind::ALL {
            for subject in [None, Some("Moda Night Owls")] {
                let parts = parts(kind, Some("ada"), 3, target_of(kind), None, subject);
                assert!(parts.iter().any(|part| part.strong), "{kind:?}");
                assert!(parts.iter().all(|part| !part.text.is_empty()), "{kind:?}");
                let joined: String = parts.iter().map(|part| part.text.as_str()).collect();
                assert_eq!(super::joined(&parts), joined);
            }
        }
    }

    #[test]
    fn a_night_without_a_title_is_named_by_its_room() {
        let named = |title: Option<&str>, room: Option<&str>| {
            subject(
                NotificationKind::NightCancelled,
                "movie_night",
                &Subject {
                    night_title: title.map(str::to_owned),
                    room: room.map(str::to_owned),
                    ..Subject::default()
                },
            )
        };
        assert_eq!(
            named(Some("Kaurismäki night"), Some("Moda Night Owls")).as_deref(),
            Some("Kaurismäki night")
        );
        assert_eq!(
            named(None, Some("Moda Night Owls")).as_deref(),
            Some("Movie Night in Moda Night Owls")
        );
        // A private conversation has no name.
        assert_eq!(named(None, None).as_deref(), Some("your Movie Night"));
    }

    #[test]
    fn a_long_subject_is_cut() {
        let phrase = subject(
            NotificationKind::ContentRemoved,
            "list",
            &Subject {
                list_title: Some("ı".repeat(400)),
                ..Subject::default()
            },
        );
        assert_eq!(phrase.unwrap().chars().count(), SUBJECT_MAX);
    }

    #[test]
    fn removed_content_is_named_by_its_kind() {
        for (target_kind, subject, expected) in [
            ("review", "Aftersun", "Your review of Aftersun was removed"),
            ("list", "Rainy days", "Your list Rainy days was removed"),
            ("room", "Moda Owls", "Your room Moda Owls was removed"),
            (
                "movie_night",
                "Moda Owls",
                "Your Movie Night in Moda Owls was removed",
            ),
            (
                "film_event",
                "Moda Owls",
                "Your Film Event in Moda Owls was removed",
            ),
        ] {
            let text = text(
                NotificationKind::ContentRemoved,
                None,
                1,
                target_kind,
                None,
                Some(subject),
            );
            assert_eq!(
                text,
                format!("{expected} because it broke the community rules.")
            );
        }
    }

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
    fn a_new_owner_is_told_so() {
        assert_eq!(
            NotificationKind::parse("room_owner"),
            Some(NotificationKind::RoomOwner)
        );
        assert_eq!(
            text(NotificationKind::RoomOwner, None, 1, "room", None, None),
            "You're now the owner of a room"
        );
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
            None,
        );
        let three = text(
            NotificationKind::DirectMessage,
            Some("deniz"),
            3,
            "conversation",
            None,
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
            None,
        );
        let profile = text(
            NotificationKind::ContentRemoved,
            None,
            1,
            "user",
            None,
            None,
        );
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
    fn verification_texts_follow_the_copy_and_add_the_reason() {
        let approved = text(
            NotificationKind::VerificationApproved,
            None,
            1,
            "verification",
            None,
            None,
        );
        let rejected = text(
            NotificationKind::VerificationRejected,
            None,
            1,
            "verification",
            Some("No link."),
            None,
        );
        let revoked = text(
            NotificationKind::VerificationRevoked,
            None,
            1,
            "verification",
            None,
            None,
        );
        assert_eq!(approved, "Your application was approved");
        assert_eq!(rejected, "Your application was not approved. No link.");
        // Revocations before the reason was required have none (stage 1).
        assert_eq!(revoked, "Your blue tick was removed");
    }

    #[test]
    fn verification_notices_are_not_screening_notices() {
        assert_eq!(
            NotificationKind::of_screening("verification_approved"),
            None
        );
    }

    #[test]
    fn a_missing_actor_reads_as_someone() {
        assert_eq!(
            text(
                NotificationKind::MatchRequested,
                None,
                1,
                "user",
                None,
                None
            ),
            "Match request from Someone"
        );
    }

    #[test]
    fn a_long_reason_is_cut() {
        assert_eq!(detail(&"x".repeat(1500)).chars().count(), DETAIL_MAX);
        assert_eq!(detail("  Spam.  "), "Spam.");
    }
}
