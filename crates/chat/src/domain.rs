//! Pure business rules of the chat area: plain Rust, no database, HTTP or async.

use std::collections::HashSet;

use kernel::{AppError, FilmEventId, FilmId, MessageId, MovieNightId, RoomId, UserId};
use serde::{Deserialize, Serialize};
use time::{Duration, OffsetDateTime, UtcOffset};
use utoipa::ToSchema;
use uuid::Uuid;

/// A room has at most this many members, the owner included (FR-11.4).
pub const ROOM_MEMBER_LIMIT: i64 = 100;
/// A user is a member of at most this many open public and private rooms, so "my rooms" stays
/// bounded (design D13). Private conversations do not count: a match opens one without the
/// other side's choice (SR-44, #297).
pub const ROOMS_PER_USER: i64 = 100;
/// A user has at most this many open private conversations, apart from the rooms (design D16,
/// SR-44). One hidden by a block does not count, so a user can always free a place.
pub const CONVERSATIONS_PER_USER: i64 = 200;
/// A room has at most this many active invite codes (design D13).
pub const ACTIVE_INVITES_PER_ROOM: i64 = 10;
/// One page of a room's removals (design D13).
pub const REMOVALS_PAGE: i64 = 50;
/// Room names have 3 to 50 characters (FR-11.1).
pub const ROOM_NAME_MIN: usize = 3;
pub const ROOM_NAME_MAX: usize = 50;
/// Room descriptions have at most 300 characters (FR-11.1).
pub const ROOM_DESCRIPTION_MAX: usize = 300;
/// Messages have 1 to 2,000 characters (FR-11.8).
pub const MESSAGE_MAX: usize = 2_000;
/// A preview of a message has at most this many characters (BG-CHAT-10).
pub const PREVIEW_MAX: usize = 140;
/// One history page (FR-11.9).
pub const HISTORY_PAGE: i64 = 50;
/// One page of the public room list (FR-11.2).
pub const PUBLIC_ROOMS_PAGE: i64 = 20;
/// A public room search has at most this many characters, as the catalogue's (SEC-CAT-02).
pub const SEARCH_MAX: usize = 100;
/// Invite codes are valid for 7 days (FR-11.3).
pub const INVITE_VALID_DAYS: i32 = 7;
/// Earlier invite codes are listed for this many days after they ended (BG-CHAT-08).
pub const EARLIER_INVITE_DAYS: i32 = 30;
/// The list of a room's earlier invite codes holds at most this many (design D13).
pub const EARLIER_INVITES_MAX: i64 = 20;
/// Invite codes have 8 characters from this alphabet: letters and digits without the look-alikes
/// `0`, `O`, `1` and `I`. 32 characters, so 5 random bits each (D4).
pub const INVITE_ALPHABET: &[u8; 32] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
pub const INVITE_CODE_LEN: usize = 8;
/// FR-15.12: this many counted spoiler marks within [`SPOILER_MARK_WINDOW_DAYS`] put the author in
/// the moderator queue. Provisional, like the requirement says.
pub const SPOILER_MARK_THRESHOLD: usize = 3;
/// FR-15.12: the counted marks must fall within this many days.
pub const SPOILER_MARK_WINDOW_DAYS: i64 = 30;
/// At most this many of an author's newest marks go to moderation at once, so the list stays
/// bounded; far more than a Moderator needs to decide.
pub const SPOILER_MARKS_HANDED_MAX: i64 = 200;

/// What kind of room: anyone can join a public room (FR-11.2); a private room needs an invite
/// code (FR-11.3); a direct room is the private conversation of two matched users (FR-11.12).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum RoomKind {
    Public,
    Private,
    Direct,
}

impl RoomKind {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Public => "public",
            Self::Private => "private",
            Self::Direct => "direct",
        }
    }

    pub(crate) fn parse(value: &str) -> Option<Self> {
        [Self::Public, Self::Private, Self::Direct]
            .into_iter()
            .find(|kind| kind.as_str() == value)
    }
}

/// A member's role inside one room (FR-11.6). It is separate from the platform role
/// (`kernel::Role`). Direct rooms have two `Member`s and no owner.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum RoomRole {
    Owner,
    Moderator,
    Member,
}

impl RoomRole {
    /// Owner or room moderator: may change or cancel the room's Movie Nights and Film Events
    /// (FR-13.10, FR-14.6), remove members and delete messages.
    pub fn can_moderate(self) -> bool {
        matches!(self, Self::Owner | Self::Moderator)
    }

    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Owner => "owner",
            Self::Moderator => "moderator",
            Self::Member => "member",
        }
    }

    pub(crate) fn parse(value: &str) -> Option<Self> {
        [Self::Owner, Self::Moderator, Self::Member]
            .into_iter()
            .find(|role| role.as_str() == value)
    }
}

/// A user's membership of a room, as `ChatService::ensure_member` returns it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
pub struct Membership {
    #[schema(value_type = uuid::Uuid)]
    pub room: RoomId,
    pub kind: RoomKind,
    pub role: RoomRole,
}

/// What "Message" opened (FR-11.12): the caller's membership of the private conversation, and
/// whether this call created it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpenedConversation {
    pub membership: Membership,
    pub created: bool,
}

/// A card in the room timeline (FR-11.15). `screenings` owns what the card shows; chat keeps
/// only its place in the timeline. In JSON: `{"type": "movie_night", "id": "…"}`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "type", content = "id", rename_all = "snake_case")]
pub enum RoomCard {
    MovieNight(MovieNightId),
    FilmEvent(FilmEventId),
}

/// The JSON of a [`RoomCard`] for the API contract: utoipa cannot describe the kernel ids inside
/// its variants, so this type only describes the shape.
#[derive(ToSchema)]
#[schema(as = RoomCard)]
#[allow(dead_code, reason = "describes the JSON of RoomCard; never built")]
pub(crate) struct RoomCardSchema {
    r#type: RoomCardKind,
    /// The Movie Night or Film Event id.
    id: Uuid,
}

#[derive(ToSchema)]
#[schema(rename_all = "snake_case")]
#[allow(dead_code, reason = "describes the JSON of RoomCard; never built")]
pub(crate) enum RoomCardKind {
    MovieNight,
    FilmEvent,
}

impl RoomCard {
    /// `(card_kind, card_id)` as stored in `chat.messages`.
    pub(crate) fn key(self) -> (&'static str, Uuid) {
        match self {
            Self::MovieNight(id) => ("movie_night", id.0),
            Self::FilmEvent(id) => ("film_event", id.0),
        }
    }

    pub(crate) fn from_key(kind: &str, id: Uuid) -> Option<Self> {
        match kind {
            "movie_night" => Some(Self::MovieNight(MovieNightId(id))),
            "film_event" => Some(Self::FilmEvent(FilmEventId(id))),
            _ => None,
        }
    }
}

/// A room to create (FR-11.1). Direct rooms are opened between matches, not created.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, ToSchema)]
pub struct NewRoom {
    pub kind: RoomKind,
    pub name: String,
    pub description: Option<String>,
}

/// A room as its members see it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct RoomDetails {
    #[schema(value_type = uuid::Uuid)]
    pub id: RoomId,
    pub kind: RoomKind,
    /// `None` for a direct room.
    pub name: Option<String>,
    pub description: Option<String>,
    pub members: i64,
    /// The viewer's role.
    pub role: RoomRole,
    /// Only for the owner of a group room with other members: who becomes the owner if the
    /// owner leaves now (the longest-standing room moderator, otherwise the longest-standing
    /// member; of a public room only a verified one, and with none the room becomes private,
    /// design D18). `null` for everyone else, in a private conversation and for a lone owner.
    pub successor: Option<ChatUser>,
    /// The other member of a private conversation; `null` for a group room, or when the other
    /// account is being deleted.
    pub other: Option<ChatUser>,
    /// The caller muted this room's counters.
    pub muted: bool,
}

/// A row of the public room list (FR-11.2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PublicRoom {
    pub id: RoomId,
    pub name: String,
    pub description: Option<String>,
    pub owner: UserId,
    pub members: i64,
}

/// A row of the user's own room list, with the unread counter (FR-11.14, FR-11.16).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MyRoom {
    pub id: RoomId,
    pub kind: RoomKind,
    /// `None` for a direct room: the client shows `other` instead.
    pub name: Option<String>,
    /// The other user of a direct room.
    pub other: Option<UserId>,
    pub role: RoomRole,
    pub members: i64,
    pub unread: i64,
    /// The user muted this room's counters (BG-CHAT-12).
    pub muted: bool,
    /// The newest item of the room the user can see (BG-CHAT-10).
    pub last: Option<TimelineItem>,
}

/// A user as the chat routes show them: the current username and the blue tick, which shows
/// wherever a name does (FR-03.4). Read for a whole answer at once (design D15).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct ChatUser {
    #[schema(value_type = uuid::Uuid)]
    pub id: UserId,
    pub username: String,
    pub verified: bool,
    /// `null`: no photo, or the viewer may not see it; show initials. Otherwise the photo is at
    /// `GET /api/profiles/{username}/photo?v={photo_version}` (profile's lobby rule).
    pub photo_version: Option<String>,
}

/// A member and their role, for the member list (FR-11.16).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Member {
    pub user: UserId,
    pub role: RoomRole,
    /// RFC 3339 UTC: when the member joined the room (BG-CHAT-04).
    pub joined_at: String,
}

/// A user removed from a room, for its owner and room moderators (FR-11.5; BG-CHAT-07).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Removal {
    pub user: UserId,
    /// RFC 3339 UTC.
    pub removed_at: String,
    /// Who removed them; `None` after that account was deleted.
    pub removed_by: Option<UserId>,
    /// The remover's username when they removed them (ADR 0020 snapshot).
    pub removed_by_name: Option<String>,
}

/// An invite code that no longer works: revoked or expired (BG-CHAT-08).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct EarlierInvite {
    pub code: String,
    #[schema(value_type = uuid::Uuid)]
    pub room: RoomId,
    pub ended: InviteEnd,
    /// RFC 3339 UTC: when it was revoked, or when it expired.
    pub ended_at: String,
}

/// How an earlier invite code ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum InviteEnd {
    Revoked,
    Expired,
}

/// An invite code of a private room (FR-11.3). Times are RFC 3339 UTC text (D9).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct Invite {
    pub code: String,
    #[schema(value_type = uuid::Uuid)]
    pub room: RoomId,
    pub expires_at: String,
}

/// The spoiler tag of a message, optionally with the film it is about (FR-11.11).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct Spoiler {
    #[schema(value_type = Option<i64>)]
    pub film: Option<FilmId>,
}

/// A message to send (FR-11.8, FR-11.11).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, ToSchema)]
pub struct NewMessage {
    pub text: String,
    pub spoiler: Option<Spoiler>,
    /// The message this one answers: a visible text message of the same room (BG-CHAT-11).
    #[serde(default)]
    #[schema(value_type = Option<uuid::Uuid>)]
    pub reply_to: Option<MessageId>,
}

/// One item of the room timeline (FR-11.9, FR-11.15), as the history returns it and the
/// `chat.message` frame carries it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TimelineItem {
    pub id: MessageId,
    pub room: RoomId,
    /// `None` only for a card whose creator deleted their account (ADR 0020).
    pub author: Option<UserId>,
    /// RFC 3339 UTC (D9).
    pub created_at: String,
    #[serde(flatten)]
    pub content: ItemContent,
    /// The message this one answers (BG-CHAT-11); `None` also after the quoted message was deleted
    /// with its author's account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply: Option<Reply>,
    /// Only Moderators and Admins see removed messages, with `removed: true` (FR-15.6).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub removed: bool,
    /// The reader blocked the author and sees the message only because they run the room
    /// (SR-16): shown collapsed. Never set when the author blocked the reader. Set by `history`
    /// and the live message, `false` elsewhere.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub from_blocked: bool,
}

impl TimelineItem {
    /// Everyone an answer names for this item: its author and the author it quotes.
    pub(crate) fn people(&self) -> impl Iterator<Item = UserId> + use<> {
        let quoted = self.reply.as_ref().and_then(|reply| reply.author);
        self.author.into_iter().chain(quoted)
    }
}

/// The message a reply quotes, as stored. Nothing is hidden here: what a reader may see of it is
/// decided when the answer is built (`ReplyView`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Reply {
    pub id: MessageId,
    pub author: Option<UserId>,
    pub body: Option<String>,
    /// The author's tag or a room moderator's mark.
    pub spoiler: bool,
    pub deleted: bool,
    pub removed: bool,
}

/// What a timeline item holds. In JSON the variant is the `kind` field.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ItemContent {
    Text {
        body: String,
        /// The author's own tag (FR-11.11).
        #[serde(skip_serializing_if = "Option::is_none")]
        spoiler: Option<Spoiler>,
        /// The owner or a room moderator marked it as a spoiler (FR-11.17).
        #[serde(skip_serializing_if = "std::ops::Not::not")]
        marked: bool,
    },
    /// "Message deleted" (FR-11.10): the text is gone.
    Deleted,
    Card {
        card: RoomCard,
    },
}

impl ItemContent {
    /// What a list row shows of the text (BG-CHAT-10): nothing of a spoiler, whoever tagged it.
    pub(crate) fn preview(&self) -> Option<String> {
        match self {
            Self::Text {
                body,
                spoiler: None,
                marked: false,
            } => Some(preview(body)),
            Self::Text { .. } | Self::Deleted | Self::Card { .. } => None,
        }
    }
}

/// The room name, trimmed, if it has 3 to 50 characters (FR-11.1).
pub(crate) fn room_name(raw: &str) -> Result<String, AppError> {
    let name = raw.trim();
    let length = name.chars().count();
    if (ROOM_NAME_MIN..=ROOM_NAME_MAX).contains(&length) {
        Ok(name.to_owned())
    } else {
        Err(AppError::Validation(format!(
            "A room name has {ROOM_NAME_MIN} to {ROOM_NAME_MAX} characters."
        )))
    }
}

/// The description, trimmed; empty means none (FR-11.1).
pub(crate) fn room_description(raw: Option<&str>) -> Result<Option<String>, AppError> {
    let Some(description) = raw.map(str::trim).filter(|d| !d.is_empty()) else {
        return Ok(None);
    };
    if description.chars().count() > ROOM_DESCRIPTION_MAX {
        return Err(AppError::Validation(format!(
            "A room description has at most {ROOM_DESCRIPTION_MAX} characters."
        )));
    }
    Ok(Some(description.to_owned()))
}

/// The message text without the white space at its end (BG-CHAT-03), if that is 1 to 2,000
/// characters and not only white space (FR-11.8). Leading white space and line breaks inside the
/// text stay, so indented text keeps its shape.
pub(crate) fn message_text(raw: &str) -> Result<&str, AppError> {
    let text = raw.trim_end();
    if text.is_empty() {
        return Err(AppError::Validation("A message cannot be empty.".into()));
    }
    if text.chars().count() > MESSAGE_MAX {
        return Err(AppError::Validation(format!(
            "Messages can be up to {MESSAGE_MAX} characters."
        )));
    }
    Ok(text)
}

/// The first [`PREVIEW_MAX`] characters of a message on one line, for a list row or a quote
/// (BG-CHAT-10): every run of white space, line breaks included, is one space.
pub(crate) fn preview(body: &str) -> String {
    let line = body.split_whitespace().collect::<Vec<_>>().join(" ");
    line.chars().take(PREVIEW_MAX).collect()
}

/// An invite code made from `random` bytes: 5 bits of each byte pick one character.
pub(crate) fn invite_code(random: [u8; INVITE_CODE_LEN]) -> String {
    random
        .iter()
        .map(|byte| char::from(INVITE_ALPHABET[usize::from(byte & 0b1_1111)]))
        .collect()
}

/// The code as stored, if `input` can be one: white space around it is ignored and letters may
/// be lower case. `None` for anything else, which callers answer as an invalid code.
pub(crate) fn normalize_invite_code(input: &str) -> Option<String> {
    let code = input.trim().to_ascii_uppercase();
    let valid = code.len() == INVITE_CODE_LEN && code.bytes().all(|b| INVITE_ALPHABET.contains(&b));
    valid.then_some(code)
}

/// The member who becomes the owner when the owner leaves, and whether the room becomes private
/// on the way (FR-11.7; SR-41 #294, SR-42 #295).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Heir {
    pub(crate) user: Uuid,
    /// A public room whose remaining members have no blue tick becomes private (FR-03.6).
    pub(crate) becomes_private: bool,
}

/// Who becomes the owner when the owner leaves (FR-11.7): the room moderators who have been
/// members longest come first, then the other members, longest-standing first. A public room
/// passes only to a verified member (SR-41, SR-42); with none, it becomes private and passes by
/// the same order. A suspended member never inherits (SR-42). `members` are the remaining
/// members, longest-standing first; `None` when nobody else is left to take it.
pub(crate) fn next_owner(
    members: &[(Uuid, RoomRole)],
    public: bool,
    verified: &HashSet<Uuid>,
    suspended: &HashSet<Uuid>,
) -> Option<Heir> {
    let candidates: Vec<Uuid> = members
        .iter()
        .filter(|(_, role)| *role == RoomRole::Moderator)
        .chain(
            members
                .iter()
                .filter(|(_, role)| *role != RoomRole::Moderator),
        )
        .map(|(user, _)| *user)
        .filter(|user| !suspended.contains(user))
        .collect();
    if public && let Some(user) = candidates.iter().find(|user| verified.contains(user)) {
        return Some(Heir {
            user: *user,
            becomes_private: false,
        });
    }
    candidates.first().map(|user| Heir {
        user: *user,
        becomes_private: public,
    })
}

/// The two users of a direct room in the stored order (`user_low < user_high`).
pub(crate) fn conversation_pair(a: Uuid, b: Uuid) -> (Uuid, Uuid) {
    if a < b { (a, b) } else { (b, a) }
}

/// `%`, `_` and `\` taken literally in a `LIKE` pattern.
pub(crate) fn like_pattern(search: &str) -> String {
    let mut pattern = String::with_capacity(search.len() + 2);
    pattern.push('%');
    for c in search.chars() {
        if matches!(c, '%' | '_' | '\\') {
            pattern.push('\\');
        }
        pattern.push(c);
    }
    pattern.push('%');
    pattern
}

/// One spoiler mark of an author, as FR-15.12 counts it: the room it was made in and when.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct MarkTime {
    pub(crate) room: Uuid,
    pub(crate) at: OffsetDateTime,
}

/// The day of `at` in Istanbul (UTC+3 all year), the "same day" of FR-15.12.
fn istanbul_day(at: OffsetDateTime) -> time::Date {
    let istanbul = UtcOffset::from_hms(3, 0, 0).unwrap_or(UtcOffset::UTC);
    at.to_offset(istanbul).date()
}

/// Which of an author's marks count (FR-15.12), as indexes into `marks`, which are oldest
/// first: a mark counts only if no counted mark of the same room falls on the same day,
/// whichever room moderator made it. The owner appoints room moderators freely, so the
/// markers of one room are not independent opinions (SR-43, #296).
pub(crate) fn counted_marks(marks: &[MarkTime]) -> Vec<usize> {
    let mut seen = HashSet::new();
    marks
        .iter()
        .enumerate()
        .filter(|(_, mark)| seen.insert((mark.room, istanbul_day(mark.at))))
        .map(|(index, _)| index)
        .collect()
}

/// Whether the counted marks reach the threshold: [`SPOILER_MARK_THRESHOLD`] of them within the
/// last [`SPOILER_MARK_WINDOW_DAYS`] days before `now` (FR-15.12).
pub(crate) fn reaches_mark_threshold(counted: &[OffsetDateTime], now: OffsetDateTime) -> bool {
    let since = now - Duration::days(SPOILER_MARK_WINDOW_DAYS);
    counted.iter().filter(|at| **at > since).count() >= SPOILER_MARK_THRESHOLD
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn only_the_owner_and_room_moderators_may_moderate() {
        assert!(RoomRole::Owner.can_moderate());
        assert!(RoomRole::Moderator.can_moderate());
        assert!(!RoomRole::Member.can_moderate());
    }

    #[test]
    fn kinds_and_roles_round_trip_through_their_stored_names() {
        for kind in [RoomKind::Public, RoomKind::Private, RoomKind::Direct] {
            assert_eq!(RoomKind::parse(kind.as_str()), Some(kind));
        }
        for role in [RoomRole::Owner, RoomRole::Moderator, RoomRole::Member] {
            assert_eq!(RoomRole::parse(role.as_str()), Some(role));
        }
        assert_eq!(RoomKind::parse("group"), None);
        assert_eq!(RoomRole::parse("admin"), None);
    }

    #[test]
    fn a_card_is_keyed_by_its_kind_and_id() {
        let id = Uuid::now_v7();
        for card in [
            RoomCard::MovieNight(MovieNightId(id)),
            RoomCard::FilmEvent(FilmEventId(id)),
        ] {
            let (kind, key) = card.key();
            assert_eq!(RoomCard::from_key(kind, key), Some(card));
        }
        assert_eq!(RoomCard::from_key("poll", id), None);
    }

    #[test]
    fn a_pair_has_one_order_whoever_comes_first() {
        let (a, b) = (Uuid::now_v7(), Uuid::now_v7());
        assert_eq!(conversation_pair(a, b), conversation_pair(b, a));
        let (low, high) = conversation_pair(b, a);
        assert!(low < high);
    }

    #[test]
    fn room_names_have_3_to_50_characters_after_trimming() {
        assert_eq!(room_name("  Film Club ").unwrap(), "Film Club");
        assert_eq!(room_name("Işık").unwrap(), "Işık");
        assert!(room_name("ab").is_err());
        assert!(room_name("   ab   ").is_err());
        assert!(room_name(&"ş".repeat(50)).is_ok());
        assert!(room_name(&"ş".repeat(51)).is_err());
    }

    #[test]
    fn an_empty_description_is_none_and_a_long_one_is_refused() {
        assert_eq!(room_description(None).unwrap(), None);
        assert_eq!(room_description(Some("   ")).unwrap(), None);
        assert_eq!(
            room_description(Some(" Fridays at nine ")).unwrap(),
            Some("Fridays at nine".into())
        );
        assert!(room_description(Some(&"a".repeat(300))).is_ok());
        assert!(room_description(Some(&"a".repeat(301))).is_err());
    }

    #[test]
    fn messages_have_1_to_2000_characters_and_lose_trailing_space() {
        assert_eq!(message_text("  hi\n").unwrap(), "  hi");
        assert_eq!(message_text("a \n b \n\n").unwrap(), "a \n b");
        assert!(message_text(&("ğ".repeat(2_000) + "   ")).is_ok());
        assert!(message_text("").is_err());
        assert!(message_text(" \n\t").is_err());
        assert!(message_text(&"ğ".repeat(2_000)).is_ok());
        assert!(message_text(&"ğ".repeat(2_001)).is_err());
    }

    #[test]
    fn previews_cut_at_140_characters_and_flatten_lines() {
        assert_eq!(
            preview("Doors at nine\nBring snacks"),
            "Doors at nine Bring snacks"
        );
        assert_eq!(preview("a \r\n\t b"), "a b");
        assert_eq!(preview(&"ğ".repeat(140)), "ğ".repeat(140));
    }

    #[test]
    fn a_spoiler_has_no_preview() {
        let text = |spoiler, marked| ItemContent::Text {
            body: "He was dead all along".into(),
            spoiler,
            marked,
        };
        let shown = text(None, false).preview();
        assert_eq!(shown.as_deref(), Some("He was dead all along"));
        assert_eq!(text(Some(Spoiler { film: None }), false).preview(), None);
        assert_eq!(text(None, true).preview(), None, "a room moderator's mark");
    }

    #[test]
    fn a_long_message_is_cut_to_140_characters() {
        let cut = preview(&"ş".repeat(141));
        assert_eq!(cut, "ş".repeat(140));
    }

    #[test]
    fn invite_codes_use_only_the_alphabet_and_every_character_of_it() {
        let code = invite_code([0, 31, 32, 255, 8, 14, 23, 24]);
        assert_eq!(code, "A9A9JQZ2");
        assert_eq!(code.len(), INVITE_CODE_LEN);
        let all: String = (0u8..32)
            .map(|n| invite_code([n; 8]).chars().next().unwrap())
            .collect();
        assert_eq!(all.as_bytes(), INVITE_ALPHABET);
        for look_alike in ['0', 'O', '1', 'I'] {
            assert!(!all.contains(look_alike));
        }
    }

    #[test]
    fn invite_codes_are_entered_case_insensitively_and_checked() {
        assert_eq!(
            normalize_invite_code(" abcd2345 ").as_deref(),
            Some("ABCD2345")
        );
        assert_eq!(normalize_invite_code("ABCD234"), None);
        assert_eq!(normalize_invite_code("ABCD23456"), None);
        assert_eq!(
            normalize_invite_code("ABCD2340"),
            None,
            "0 is not in the alphabet"
        );
        assert_eq!(normalize_invite_code("ABÇD2345"), None);
    }

    fn heir(user: Uuid, becomes_private: bool) -> Option<Heir> {
        Some(Heir {
            user,
            becomes_private,
        })
    }

    fn none() -> HashSet<Uuid> {
        HashSet::new()
    }

    #[test]
    fn the_longest_standing_room_moderator_becomes_the_owner() {
        let (first, moderator, later) = (Uuid::now_v7(), Uuid::now_v7(), Uuid::now_v7());
        let members = [
            (first, RoomRole::Member),
            (moderator, RoomRole::Moderator),
            (later, RoomRole::Moderator),
        ];
        assert_eq!(
            next_owner(&members, false, &none(), &none()),
            heir(moderator, false)
        );
    }

    #[test]
    fn without_room_moderators_the_longest_standing_member_becomes_the_owner() {
        let (first, second) = (Uuid::now_v7(), Uuid::now_v7());
        let members = [(first, RoomRole::Member), (second, RoomRole::Member)];
        assert_eq!(
            next_owner(&members, false, &none(), &none()),
            heir(first, false)
        );
        assert_eq!(next_owner(&[], false, &none(), &none()), None);
    }

    #[test]
    fn a_public_room_passes_only_to_a_verified_member() {
        // SR-41, SR-42: the blue tick is what lets a room be public (FR-03.6).
        let (moderator, member, verified) = (Uuid::now_v7(), Uuid::now_v7(), Uuid::now_v7());
        let members = [
            (moderator, RoomRole::Moderator),
            (member, RoomRole::Member),
            (verified, RoomRole::Member),
        ];
        let ticks = HashSet::from([verified]);
        assert_eq!(
            next_owner(&members, true, &ticks, &none()),
            heir(verified, false)
        );
    }

    #[test]
    fn a_public_room_without_a_verified_member_becomes_private() {
        let (moderator, member) = (Uuid::now_v7(), Uuid::now_v7());
        let members = [(member, RoomRole::Member), (moderator, RoomRole::Moderator)];
        assert_eq!(
            next_owner(&members, true, &none(), &none()),
            heir(moderator, true)
        );
    }

    #[test]
    fn a_suspended_member_never_inherits() {
        // SR-42: the next one in line takes the room, verified or not by the same rule.
        let (moderator, member, verified) = (Uuid::now_v7(), Uuid::now_v7(), Uuid::now_v7());
        let members = [
            (moderator, RoomRole::Moderator),
            (member, RoomRole::Member),
            (verified, RoomRole::Member),
        ];
        let banned = HashSet::from([moderator]);
        assert_eq!(
            next_owner(&members, false, &none(), &banned),
            heir(member, false)
        );
        let ticks = HashSet::from([verified]);
        let banned = HashSet::from([verified]);
        assert_eq!(
            next_owner(&members, true, &ticks, &banned),
            heir(moderator, true)
        );
        // Only suspended members left: nobody takes the room.
        let banned = HashSet::from([moderator, member, verified]);
        assert_eq!(next_owner(&members, false, &none(), &banned), None);
    }

    #[test]
    fn like_patterns_take_wildcards_literally() {
        assert_eq!(like_pattern("film"), "%film%");
        assert_eq!(like_pattern("50%_off\\"), "%50\\%\\_off\\\\%");
    }

    #[test]
    fn timeline_items_serialize_with_a_kind() {
        let item = TimelineItem {
            id: MessageId(Uuid::nil()),
            room: RoomId(Uuid::nil()),
            author: Some(UserId(Uuid::nil())),
            created_at: "2026-11-16T09:00:00.000000Z".into(),
            content: ItemContent::Text {
                body: "hi".into(),
                spoiler: Some(Spoiler {
                    film: Some(FilmId(603)),
                }),
                marked: false,
            },
            reply: None,
            removed: false,
            from_blocked: false,
        };
        let json = serde_json::to_value(&item).unwrap();
        assert_eq!(json["kind"], "text");
        assert_eq!(json["body"], "hi");
        assert_eq!(json["spoiler"]["film"], 603);
        assert!(json.get("removed").is_none());
        assert!(json.get("marked").is_none());

        let card = ItemContent::Card {
            card: RoomCard::MovieNight(MovieNightId(Uuid::nil())),
        };
        let json = serde_json::to_value(&card).unwrap();
        assert_eq!(json["kind"], "card");
        assert_eq!(json["card"]["type"], "movie_night");
    }

    // FR-15.12: counting spoiler marks.

    fn at(text: &str) -> OffsetDateTime {
        OffsetDateTime::parse(text, &time::format_description::well_known::Rfc3339).unwrap()
    }

    fn mark(room: Uuid, time: &str) -> MarkTime {
        MarkTime { room, at: at(time) }
    }

    #[test]
    fn one_room_counts_once_a_day_whoever_marks() {
        // SR-43: the owner can appoint any member as room moderator, so three markers of one
        // room are not three independent opinions.
        let film_club = Uuid::now_v7();
        let marks = [
            mark(film_club, "2026-12-01T09:00:00Z"),
            mark(film_club, "2026-12-01T12:00:00Z"),
            mark(film_club, "2026-12-01T20:59:00Z"),
        ];
        assert_eq!(counted_marks(&marks), vec![0]);
    }

    #[test]
    fn the_day_is_the_istanbul_day() {
        let film_club = Uuid::now_v7();
        // 20:59 and 21:00 UTC are 23:59 and 00:00 in Istanbul: two days.
        let marks = [
            mark(film_club, "2026-12-01T20:59:00Z"),
            mark(film_club, "2026-12-01T21:00:00Z"),
        ];
        assert_eq!(counted_marks(&marks), vec![0, 1]);
    }

    #[test]
    fn two_rooms_count_twice_on_one_day() {
        let (film_club, festival) = (Uuid::now_v7(), Uuid::now_v7());
        let marks = [
            mark(film_club, "2026-12-01T09:00:00Z"),
            mark(festival, "2026-12-01T09:05:00Z"),
            mark(film_club, "2026-12-01T09:10:00Z"),
        ];
        assert_eq!(counted_marks(&marks), vec![0, 1]);
    }

    #[test]
    fn three_counted_marks_within_30_days_reach_the_threshold() {
        let now = at("2026-12-31T09:00:00Z");
        let counted = [
            at("2026-12-01T09:00:01Z"),
            at("2026-12-15T09:00:00Z"),
            at("2026-12-31T09:00:00Z"),
        ];
        assert!(reaches_mark_threshold(&counted, now));
        assert!(!reaches_mark_threshold(&counted[1..], now));
    }

    #[test]
    fn marks_spread_over_31_days_do_not() {
        let now = at("2027-01-01T09:00:00Z");
        let counted = [
            at("2026-12-01T09:00:00Z"),
            at("2026-12-15T09:00:00Z"),
            at("2027-01-01T09:00:00Z"),
        ];
        assert!(!reaches_mark_threshold(&counted, now));
    }
}
