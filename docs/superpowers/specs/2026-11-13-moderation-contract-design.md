# Moderation contract design

- **Date:** 2026-11-13
- **Author:** @itu-itis23-ciftcia22 (moderation owner)
- **Plan:** T-15 (part of WBS-15.1), FR-02.8, FR-15.1–FR-15.8; FR-15.12 (section 11, added
  2026-11-22)
- **Reviewers:** @tahacali (chat, notification), @cigdemahmet27 (profile), @eemreyazc (architecture)

## 1. Why a contract first

Chat, profile and screenings must pass every user text through the filter before they store it,
and every area that owns reportable content must let moderation read and remove it. This
document fixes the interface between moderation and those areas so that they can build against
it now. The real queue, reports table, word lists and jobs follow in the moderation backend
(WBS-15.1). It also records three decisions:

- **K1:** how `profile` uses the filter. `profile` and `moderation` are both in layer 2, so
  neither can depend on the other.
- **K2:** `screenings` depends on `moderation`.
- **K5:** how moderation shows and removes content that lives in other schemas.
- **K6:** how `chat` hands repeated spoiler marks to moderation (FR-15.12, section 11, added
  2026-11-22 after #59).

## 2. Vocabulary

```rust
/// A kind of content that moderation can screen, queue and remove (FR-02.8).
pub enum ContentKind { User, Review, List, Message, Room, MovieNight, FilmEvent }

/// One piece of content. `id` is the owning area's own id.
pub struct ContentRef { pub kind: ContentKind, pub id: Uuid }
```

| Kind         | `id`           | Owner area   | Covers                                     |
| ------------ | -------------- | ------------ | ------------------------------------------ |
| `User`       | `UserId`       | `profile`    | the account: display name, bio, photo      |
| `Review`     | review id      | `profile`    | a diary review                             |
| `List`       | list id        | `profile`    | a custom list's title and description      |
| `Message`    | `MessageId`    | `chat`       | room and private messages                  |
| `Room`       | `RoomId`       | `chat`       | room name and description                  |
| `MovieNight` | `MovieNightId` | `screenings` | Movie Night texts                          |
| `FilmEvent`  | `FilmEventId`  | `screenings` | Film Event note, festival and ticket links |

The ids are plain `Uuid`, so moderation needs no id type from another area. In JSON a kind is
written in `snake_case` (`"movie_night"`).

## 3. Screening text before it is stored (FR-15.1–FR-15.3)

```rust
impl ModerationService {
    /// Checks `text` written by `author` for `target` before the caller stores it.
    ///
    /// - allow: `Ok(())`.
    /// - flag: `Ok(())`. The text is stored by the caller and added to the moderator queue.
    /// - block: `Err(AppError::Validation(reason))`. The caller stores nothing.
    ///
    /// Words, spam patterns and links are all checked here. In flag-only mode (FR-15.2) there is
    /// no block.
    pub async fn screen(&self, author: UserId, target: ContentRef, text: &str) -> Result<(), AppError>;

    /// The link rule alone, for URL fields such as a Film Event's festival and ticket links
    /// (FR-14.1, FR-15.3): only `https://`, and the domain is not on the blocked list.
    pub fn check_link(&self, url: &str) -> Result<(), AppError>;
}
```

**One call, before storing.** The caller creates the content's id first (`Uuid::now_v7()`), calls
`screen`, then inserts. A flag is queued during `screen`, so the caller does not have to make a
second call after the insert and cannot forget it. If the insert then fails, the queue holds an
item for content that does not exist. The moderator sees the stored snapshot (section 5), and
removing it is a no-op. This happens only when the database fails, so it is acceptable.

For an edit (a new bio, a renamed room) the caller screens the new text with the existing id.

**Speed (NFR-31).** The word lists, the blocked domains and the mode are kept in memory and
reloaded when a moderator changes them (FR-15.9). A clean or blocked text makes no database
call. A flag, or a text that contains a link (section 6), makes one insert.

**Rules (pure, in `domain.rs`):**

- Each word list entry has an action, `block` or `flag`, and the lists cover Turkish and
  English. Matching ignores case and works on whole words. An upper-case word can be Turkish or
  English, so both lower-case forms are tried (`I` → `ı` and `I` → `i`, `İ` → `i`). A
  lower-case `ı` and `i` stay different, so `kır` does not match `kir`. List entries are
  lower-cased the same way, so an entry written `IŞIK` matches `ışık`.
- The same author sending the same text repeatedly in a short time is spam. The exact limits
  are set and tested in the backend.
- Links: any `scheme://`, `javascript:`, `data:`, `vbscript:`, `file:` or `www.` in the text
  is checked, also inside a word-joined token such as `Trailer:https://…` or Markdown
  `[x](https://…)`. A scheme or `www.` counts only where a word starts, so `metadata:` is not a
  link. Only `https` is allowed. A blocked domain or one of its subdomains blocks the text.
- The host is compared as a browser opens it: user info and port are dropped, a backslash ends
  the host as `/` does, `%xx` escapes are decoded and the dots `。` `．` `｡` count as `.`.
- Flag-only mode turns every block into a flag.

**Why `Validation` and no new error code.** A blocked text is a validation failure of the input:
the client shows the message and keeps the text in the box. The message names the reason
("contains a blocked word", "links must use https", "links to a blocked site") and never echoes
the matched word. A dedicated `content_blocked` code would be a kernel change and need an ADR
(ADR 0016). Nothing on the client needs it yet.

## 4. K1: profile uses the filter through its own trait

`profile` cannot depend on `moderation` (same layer). Following
`identity::RelationshipLookup`, `profile` declares the port it needs, and `services/api`
implements it with `ModerationService`:

```rust
// crates/profile: owned by profile, written in this contract with @cigdemahmet27's review
#[async_trait]
pub trait TextScreen: Send + Sync {
    /// Same meaning as `ModerationService::screen`.
    async fn screen(&self, author: UserId, target: ProfileText, text: &str) -> Result<(), AppError>;
}

pub enum ProfileText { Profile(UserId), Review(Uuid), List(Uuid) }
```

The adapter (`services/api/src/adapters.rs`) maps `ProfileText` to a `ContentRef` and forwards
the call. `ProfileService::new` takes an `Arc<dyn TextScreen>`. `profile` tests use a fake that
blocks one fixed word.

The adapter has to live in `services/api`. `moderation` cannot implement a `profile` trait for
the same reason that `profile` cannot call `moderation`. No crate dependency changes, so the
layer graph stays as it is.

## 5. K5: content that lives in other schemas

`moderation` reads only its own schema. It still has to show reported content in the queue and
remove it. Two mechanisms do this:

1. **Snapshots.** When content is flagged (`screen`), reported (section 7) or linked
   (section 6), moderation stores a copy of the text and the author in its own schema. The queue
   shows that copy, so it still shows what was reported after the author edits or deletes the
   content. A `ContentSnapshot` may have no author (`author: None` with the owner's
   `author_name` snapshot): content that stays after its author deleted their account (a Movie
   Night, a Film Event) is still reported, scanned and removed, without a suspension or a notice
   to the author (SR-22, added 2026-12-21).
2. **`ContentSource`**: a trait declared in `moderation` and implemented once for each owner
   area:

```rust
#[async_trait]
pub trait ContentSource: Send + Sync {
    /// The author and the current text of the item, as `viewer` may see it.
    /// `NotFound` if it does not exist or `viewer` may not see it (blocked, private, removed).
    async fn snapshot(&self, viewer: &Actor, id: Uuid) -> Result<ContentSnapshot, AppError>;

    /// Hides the item from everyone except Moderators and Admins (FR-15.6). A Movie Night or Film
    /// Event is cancelled, which notifies its participants as a normal cancellation does.
    /// Calling it twice, or for an id that no longer exists, is `Ok`.
    async fn remove(&self, id: Uuid) -> Result<(), AppError>;
}

pub struct ContentSnapshot { pub author: UserId, pub text: String }
```

| Kind                      | Implemented by                                                           |
| ------------------------- | ------------------------------------------------------------------------ |
| `Message`, `Room`         | `chat`                                                                   |
| `MovieNight`, `FilmEvent` | `screenings`                                                             |
| `User`, `Review`, `List`  | `services/api` adapter over `ProfileService` (same-layer rule, as in K1) |

For `ContentKind::User`, `remove` clears the profile fields (display name, bio, photo). It does
not hide the account: only identity's suspension hides an account (FR-02.10, `AccessPolicy`).
Moderation keeps no suspension state of its own; it asks identity's service to suspend (that API
comes with identity's authorization work). The three fields are cleared together on purpose: a
report or flag on `User` is about the profile as a whole (FR-02.8 "report a user"), the moderator
decides from the stored snapshot of all three, and the user can set a new name, bio and photo at
once, which pass the filter again. A custom list is its own kind (`List`), so removing a list
does not touch the profile.

`services/api/src/state.rs` registers them after the services are built:
`moderation.set_source(ContentKind::Message, Arc::new(chat.clone()))`. Moderation is built before
chat and screenings, so the sources are bound late, as identity's `RelationshipLookup` is. A
kind without a source makes reports of that kind fail with `Internal`. Once every area
registers its source, a test in `services/api` checks that `missing_sources()` is empty.

**Removal is a direct call, not an event.** Hiding removed content is a visibility rule, and the
architecture keeps visibility rules synchronous. Removal happens in this order:

1. `ContentSource::remove`
2. the decision is stored
3. `DomainEvent::ContentRemoved` is published for the side effects

Each area keeps a `removed_at` column (or similar) and filters it in its own SQL, except for
staff.

**Event (new kernel variant, allowed by ADR 0016):**

```rust
/// Moderation removed a piece of content (FR-15.6). The owning area has already hidden it.
ContentRemoved { author: UserId, kind: &'static str, id: Uuid, reason: String }
```

`notification` (@tahacali) turns it into the author's notification with the reason (FR-12.1).
`kind` is the `snake_case` name from section 2. It is a string so that the kernel does not
need moderation's enum.

## 6. Blocked domains found later (FR-15.4)

Moderation cannot search other areas' tables for links. So `screen` records every accepted text
that contains a link: target, author, domains and a text copy, in `moderation.linked_content`.
When a domain is added to the blocked list, the 5-minute job searches this table and queues the
matches. The table holds only texts that contain links, and it is visible only to staff, like
the queue.

_Built 2026-12-11 with changes:_ the table keeps only the link hosts, not a copy of the text; the
scan reads the current text from the owner area. See
`2026-12-11-moderation-linked-content-design.md`.

## 7. Reports (FR-02.8)

Reports live in `moderation` (identity spec, open question 1, option A, agreed on PR #23).

```rust
impl ModerationService {
    /// `reporter` reports `input.target`. The report joins the target's queue item (FR-15.5).
    ///
    /// - `NotFound`: the target does not exist or `reporter` cannot see it (asked through
    ///   `ContentSource::snapshot`, so a blocked or private item cannot be probed). A user
    ///   (`ContentKind::User`) the reporter has met (a private conversation, a shared room, a
    ///   match or a match request: the `Encounters` port) is reported anyway, with the username
    ///   as the copy, so a block or a private profile does not make them unreportable (SR-20).
    /// - `Validation`: reporting one's own content, a comment longer than 500 characters, or a
    ///   comment with a link that breaks the link rule.
    /// - Reporting the same target twice is `Ok` and counts once.
    pub async fn report(&self, reporter: &Actor, input: NewReport) -> Result<(), AppError>;
}

#[derive(Deserialize, ToSchema)]
pub struct NewReport { pub target: ContentRef, pub reason: ReportReason, pub comment: Option<String> }

#[derive(Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ReportReason { Spam, Harassment, HateSpeech, SexualContent, Spoiler, Other }
```

**HTTP (lands in the moderation backend, once the `Actor` extractor from auth-core's kernel part
is on `develop`):**

| Route               | Auth   | Body        | Success | Errors                              |
| ------------------- | ------ | ----------- | ------- | ----------------------------------- |
| `POST /api/reports` | Bearer | `NewReport` | `204`   | `401`, `404` (target), `422`, `429` |

**The comment** passes the link rule only (`Filter::check_links`), not the word lists: a report
about hate speech often has to quote the word it reports. Staff see the comment as plain text,
with no clickable links.

The reported user never sees who reported them. Only the staff queue shows reporters. The
reporter later sees "reviewed" and nothing else (FR-15.8, backend).

## 8. K2: `screenings` depends on `moderation`

Movie Night texts and Film Event notes and links must be screened (FR-14.1, FR-15.1), and
screenings implements `ContentSource` for its two kinds. `screenings` (layer 5) gets
`moderation.workspace = true` in its `Cargo.toml`. It is a downward dependency, so the layer
graph does not change. `screenings/CLAUDE.md` and `moderation/CLAUDE.md` list it.

## 9. What this contract PR contains

- `moderation`: `ContentKind`, `ContentRef`, `ContentSnapshot`, `ContentSource`, `NewReport`,
  `ReportReason`, and `ModerationService::{screen, check_link, report, set_source, missing_sources}` with their
  doc comments.
  - **Real:** the pure rules in `domain.rs` (three-way verdict, Turkish case folding, link rule,
    flag-only), `check_link`, the block path of `screen`, the source registry, and `report`'s
    validation and visibility check.
  - **Stubs, until the backend part:** flag and link records are not stored yet, `report` does
    not store the report, and the word lists start empty until the backend loads them from
    the database. The link rule already applies, so `http://` gives callers a blocked text to
    test with.
- `kernel`: `DomainEvent::ContentRemoved`.
- `profile`: `TextScreen`, `ProfileText` (`Profile`, `Review`, `List`). `ProfileService::new` is unchanged until profile's
  backend uses the trait.
- `screenings/Cargo.toml`: the `moderation` dependency (K2).
- `services/api`: the `TextScreen` adapter. The `ContentSource` registrations come with each
  area's backend.
- Tests first: `domain.rs` unit tests for the three verdicts, Turkish folding, whole-word
  matching, every link case of FR-15.3 and flag-only mode. `crates/moderation/tests/` checks
  that a blocked text is refused with `Validation`, that reporting one's own content is refused,
  that a hidden target gives `NotFound`, and that a kind without a source gives `Internal`.

## 10. Not decided here

- The real word lists and the labelled TR/EN test set (NFR-36, R-04) are part of the backend
  part.
- Queue, decision and word-list routes are web-only, for staff. They are designed with the
  moderator screens (WBS-15.2).
- Whether a dedicated `content_blocked` error code is worth an ADR. Not unless a client needs to
  tell it apart from other validation errors.

## 11. K6: spoiler marks from chat (FR-15.12)

_Added 2026-11-22._ FR-15.12 (#59) is split between the two areas, as agreed on #59: `chat`
stores the marks and counts them, moderation keeps the queue item and the evidence, and a
platform Moderator decides. `chat` (layer 4) calls `ModerationService` directly, a downward call
like `screen`.

**Who does what**

| Step                                                                   | Area                   |
| ---------------------------------------------------------------------- | ---------------------- |
| Store a mark and its removal (FR-11.17); who marked, when, which room  | `chat`                 |
| One room on the same day counts once (SR-43); 3 counted in 30 days     | `chat`                 |
| Marks made before the user's last closed spoiler item no longer count  | `chat` asks moderation |
| Open the queue item, or join the open one, with a copy of each message | moderation             |
| Dismiss or suspend (FR-15.7); never automatic                          | Moderator              |

```rust
/// One counted spoiler mark of a user, as `chat` hands it over.
pub struct SpoilerMark {
    pub message: Uuid,
    pub room: RoomId,
    /// The message text when it was marked. `chat` keeps the text of deleted messages, so a
    /// deleted message still arrives with its text.
    pub text: String,
    pub marked_by: UserId,
    pub marked_at: OffsetDateTime,
}

impl ModerationService {
    /// `author`'s counted spoiler marks (FR-15.12). `chat` calls it when the author reaches the
    /// threshold, and again whenever the counted marks of an author with an open item change
    /// (a new counted mark, or a mark removed).
    ///
    /// - Opens the author's queue item (`ContentKind::User`, id = the author), or joins the open
    ///   one, as a report does (FR-15.5).
    /// - `marks` is the whole current set: a mark not in it is dropped from the open item, so a
    ///   repeated call is harmless and a failed call is repaired by the next one.
    /// - Stores `text` and the author as given. It does not call `MessageSource::snapshot`,
    ///   which answers `NotFound` for a deleted message, so deleting a marked message cannot
    ///   erase the evidence.
    /// - An empty set with an open item leaves the item open; the Moderator dismisses it.
    pub async fn spoiler_marks(
        &self,
        author: UserId,
        marks: Vec<SpoilerMark>,
    ) -> Result<(), AppError>;

    /// When the author's last item with spoiler marks was closed (dismissed or decided), or
    /// `None`. Marks made before it no longer count (FR-15.12: "after a dismissed item, one new
    /// mark creates no item"). An item closed for reports alone does not reset the count.
    pub async fn spoiler_marks_closed_at(
        &self,
        author: UserId,
    ) -> Result<Option<OffsetDateTime>, AppError>;
}
```

**Why `chat` sends the text and the author** (@tahacali on #59): the author can delete a marked
message before the third mark, and `MessageSource::snapshot` then answers `NotFound`. Chat keeps
the text of deleted messages, so it can hand over what the room moderator saw.

**Storage (moderation backend):** `moderation.spoiler_marks` (item, message, room, text,
`marked_by` with `ON DELETE SET NULL` and a `marked_by_name` snapshot, `marked_at`), following
the reports table (ADR 0020). The queue item shows the marks with who marked each message and
when; the counts and the detail route grow a `spoiler_marks` list.

**Order and failure:** `chat` commits the mark first and calls `spoiler_marks` after the commit.
If the call fails, the mark is stored and the next call (the next mark or removal) sends the
whole set again. The threshold (3 in 30 days, provisional) is a constant in `chat`'s
`domain.rs`; moderation does not recount.

**Not here:** private conversations have no room moderators, so no marks (FR-11.17); the
notification to the author (T-12) is chat's.

**As built (2026-12-12, FR-11.17 and FR-15.12 in one change):**

- `spoiler_marks(author, marks, reached)`: chat also says whether the counted marks reach the
  threshold. With `reached` the call opens or joins the author's item; without it, only an open
  item is updated. Chat always calls after a change, since only moderation knows whether an item
  is open, and moderation still does not count.
- `SpoilerMark` carries `room_name`, the room's name for the staff view, and `marked_by` is an
  `Option<UserId>`: `None` after the room moderator deleted their account. An existing row then
  keeps `marked_by_name`.
- Chat sends the counted marks made after `spoiler_marks_closed_at`, at most the newest 200. The
  threshold of 3 marks in 30 days applies when an item is opened; an open item shows every
  counted mark it was sent.
- "Same day" is the Istanbul day (UTC+3), like the release reminders. Marks whose room
  moderator deleted their account count as one moderator.
- A spoiler item opened by marks has a fixed text ("Room moderators marked messages of this
  user as spoilers."); a later profile report replaces it with the profile, as for any item.
