# `notification` crate

In-app notifications for matches, messages, invitations, votes and reminders, stored and delivered live.

- **Plan:** T-12 Notifications
- **Owner:** @tahacali
- **Layer:** 3 (see the layer graph in `/CLAUDE.md`)
- **May depend on:** `kernel`, `identity`, `realtime` (already in `Cargo.toml`; do not add crates from the same or a higher layer)
- **Used by:** `chat` (`mark_conversation_read`, BG-CHAT-14); otherwise it listens to events

## Layout

`domain.rs` pure rules (unit tests next to them) · `store.rs` SQL on the `notification` schema only ·
`service.rs` use cases, the only door other crates use · `http.rs` routes + `ApiDoc`. Split a
file into a folder (`store/`, `http/`) when it grows; keep the four roles.

Design: `docs/superpowers/specs/2026-11-28-notification-backend-design.md`.

## Owns

- Schema `notification`: `notifications`, one row per recipient (kind, actor, target, room,
  the subject's name, film and poster, counter, event key, read mark). Migrations: `db/migrations/*_notification_*.sql`.
- Routes: `GET /api/notifications?page=` (`&unread=true`: only unread), `GET /api/notifications/unread`,
  `POST /api/notifications/{id}/read`, `POST /api/notifications/read-all`.
- Jobs: `delete_older_than(now)` (90 days, FR-12.8), called hourly from `services/api/src/main.rs`.
- Events: listens to `MatchRequested`, `MatchRequestWithdrawn` (deletes the target's unread
  request notice, #136), `MatchApproved` (also marks the other side's request notice read,
  BG-SOC-05), `MatchRequestDeclined` (only marks the target's request notice read; the requester
  gets nothing), `DirectMessageSent`, `RoomModeratorAppointed`, `RoomOwnerChanged` (a
  `room_owner` notice to the new owner, BG-CHAT-13),
  `RoomMemberRemoved`, `RoomMemberLeft`, `RoomClosed`, `ContentRemoved`, `SpoilerMarked` (a
  `spoiler_marked` notice to the author, target `room`, key per message, no actor; FR-11.17),
  `SpoilerMarkRemoved` (deletes that notice while unread), `ScreeningNotice` and
  `VerificationDecided` (the applicant's `verification_*` notice, no actor, target
  `verification` = the application id) and `ReleaseUpcoming` (a `release_reminder` to each
  watcher, target `film`; the TMDB id is in `target_id`'s low 64 bits and in the view's `film`;
  key `release:{film}:{day in Istanbul}`, once even after it was read; FR-06.7, #220) and
  `ReportsReviewed` (a `report_reviewed` notice to each reporter, no actor, target `report` =
  the queue item, never the content; key `report_reviewed:{item}`; FR-15.8)
  (`services/api/src/jobs.rs`, `notify_from_events`).
- Port: `ReleaseWatchers` (`src/release.rs`): who has a film on their watchlist and its title.
  `services/api` implements it with profile and catalog (`adapters.rs`,
  `WatchlistReleaseWatchers`).
- Port: `NoticeSubjects` (`src/subjects.rs`, BG-SOC-07): what a room, Movie Night, Film Event,
  review or list is called and the film it is about. `services/api` implements it with lookups of
  chat, screenings, profile and catalog (`adapters.rs`, `NoticeSubjectsAdapter`).
- Port: `NotificationPhotos` (`src/photos.rs`, #485): the `photo_version` of the users notices
  are about that the reader may see (profile's lobby rule), read with the names on every list
  and live notice. `services/api` implements it with profile (`adapters.rs`,
  `ProfileNotificationPhotos`); a failed lookup leaves the photos out (initials).
- Frames to `Topic::User`: `notification.created` and `notification.updated` (a combined
  message, or a removal notice with a new reason) with `NotificationFrame { notification,
unread }`; `notification.read` with
  `NotificationReadFrame { id | null, unread }`; `notification.deleted` with
  `NotificationDeletedFrame { ids, unread }` when notices are deleted (below). All are schemas
  in the contract.
- Web: the bell and `/notifications` in `apps/web/src/features/notification/` (design,
  section 8).
- App: the bell's counter, the notification center (M-NOTIF-01) and the in-app banner
  (M-NOTIF-02) in `apps/mobile/lib/features/notification/` (design, section 9).

## Public API

- `NotificationService::new(db, identity, verification, hub)`, then
  `with_release_watchers(port)` (without it `ReleaseUpcoming` is logged and dropped) and
  `with_subjects(NoticeSubjects)` (the names a notice shows, BG-SOC-07; `NoticeSubjectsAdapter`
  in `services/api/src/adapters.rs`) and `with_photos(NotificationPhotos)` (the actors' photos,
  #485; `ProfileNotificationPhotos`).
- `mark_conversation_read(actor, room)` (BG-CHAT-14): chat calls it when a conversation is read,
  after its membership check. Marks the actor's own unread `direct_message` notice of that room
  and sends `notification.read` to their connections; other notices of the room stay, and so
  does a hidden one (blocked or suspended author), as with `mark_read`.
- `handle_event(&DomainEvent)`: the only way notifications are created; other events are ignored.
- `list(actor, page)`, `list_unread(actor, page)`, `unread(actor)`, `mark_read(actor, id)`,
  `mark_all_read(actor)`, `delete_older_than(now)`.
- Types: `NotificationKind`, `NotificationView`, `NotificationUser`, `NotificationPage`,
  `UnreadCount`, `NotificationFrame`, `NotificationReadFrame`, `NotificationDeletedFrame`,
  `ReleaseWatchers`, `ReleasedFilm`, `NotificationTextPart`, `NoticeSubjects`, `Subject`,
  `SubjectFilm`, `SubjectOf`, `NotificationPhotos`.

## Adding a notification

1. The publishing area puts the recipients into the event (`notification` is below `chat` and
   `screenings`, so it never asks them who is in a room).
2. Add the kind to `NotificationKind`, its text to `domain::parts` (the key part strong, a generic
   text when the subject is `None`) and to `design/copy.md`, what it stores of its subject to
   `domain::subject`, a `match` arm in `handle_event`, and the kind to the `CHECK` list in a new
   migration.
3. A test in `tests/notifications.rs`: the expected users get one notice of the right kind,
   nobody else does (FR-12.1).

## Rules for this area

- Store the notification, then publish it to `realtime::Topic::User(id)`.
- Check `identity` before sending: no notifications from a blocked or suspended user.
- Handlers must be idempotent: the same event can arrive twice. One unread notice per
  recipient and `event_key` (partial unique index); only `direct_message` combines, and an
  unread `content_removed` takes a later removal's other reason (`NewRow::refresh`, #465).
- Blocks and current suspensions are filtered on every read (`policy.blocked_with`,
  `policy.suspended_now`); leaving or closing a room and removed content delete the notices
  they hide (design B2). Tests: `tests/blocks.rs`. Every delete that a user can see goes out
  as `notification.deleted` to that user's connections (`announce_deleted`), so open lists
  and bells follow without a reload (`tests/notifications.rs`, "Live deletes"); the 90-day
  cleanup sends nothing.
- The text is written when read (`domain::parts`; `text` is the parts joined) from the current
  username; only ids, the removal reason and a snapshot of the subject's name and poster are
  stored. The snapshot is taken once per event (`about`), so a later rename does not reach an
  older notice. Without a name (old rows, a failed lookup) the generic text is used: a missing
  name never holds back a notice.
- A name is only stored for someone who could see it when the notice was made: ask the port only
  for what the event is about (SEC-NOTIF-04). Moderation's removal deletes the notices with it.
- `film_id` refers to the catalogue: a missing film is an error, while a missing user means the
  account is gone and the notice is dropped. Tests insert the film first (`common::film`).

## Using identity

Contract defined in `docs/superpowers/specs/2026-11-07-identity-auth-design.md` (§10–11, §20);
available once identity's auth-core is on `develop`.

- Handlers take `actor: kernel::Actor` (login required; add `security(("bearer" = []))` to the
  `#[utoipa::path]`) or `actor: Option<Actor>` (anonymous allowed). Never parse tokens.
- Reference users only by `UserId` (`REFERENCES identity.users(id)`); usernames can change.
- Tests: create users with `identity::testing::register_and_verify` (dev-dependency
  `identity = { workspace = true, features = ["test-util"] }`) or the seeded demo users.
- Before delivering: skip when `policy.is_blocked(sender, recipient)` or
  `policy.is_suspended(sender)`. Live delivery goes through `realtime` (see its `CLAUDE.md`).
