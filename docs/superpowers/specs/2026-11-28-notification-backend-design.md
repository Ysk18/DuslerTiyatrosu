# Notification backend design (WBS-12.1)

- **Status:** accepted (decisions B1–B4 by @tahacali, 2026-11-28)
- **Owner:** @tahacali
- **Requirements:** FR-12.1–FR-12.8, UC-12.1, UC-12.2 (FR-12.9 is the web and mobile bell)
- **Reviewers:** @eemreyazc (identity checks), @itu-itis23-ciftcia22 (`ScreeningNotice`),
  @Ysk18 (match notifications), @cigdemahmet27 (`services/api`)

## 1. What a notification is

One row per recipient in `notification.notifications`:

| Column                                | Meaning                                                                                                       |
| ------------------------------------- | ------------------------------------------------------------------------------------------------------------- |
| `id`                                  | `Uuid::now_v7()`                                                                                              |
| `recipient_id`                        | who sees it (`identity.users`, `ON DELETE CASCADE`)                                                           |
| `kind`                                | the type (section 3), checked by a `CHECK` list                                                               |
| `actor_id`                            | the user who caused it, if any (`ON DELETE CASCADE`, see below)                                               |
| `target_kind`                         | what the link opens: `user`, `conversation`, `room`, `movie_night`, `film_event` or a content kind            |
| `target_id`                           | its id                                                                                                        |
| `room_id`                             | the room it belongs to, if any; used to hide it when the recipient leaves (B2)                                |
| `detail`                              | the removal reason of `content_removed`, the note of a verification decision, the title of a release reminder |
| `subject`                             | the name of what it is about when it was made (a room, a night, a film, a list); null for older rows          |
| `film_id`, `poster_path`              | the film it names and its poster (BG-SOC-08)                                                                  |
| `count`                               | how many private messages it combines (FR-12.7), otherwise 1                                                  |
| `event_key`                           | what makes two events "the same" (FR-12.6)                                                                    |
| `source`                              | the id of the last event folded in (the message id for `direct_message`)                                      |
| `created_at`, `updated_at`, `read_at` | the time shown is `updated_at`; unread while `read_at` is null                                                |

- **`actor_id` cascades:** what the actor did (a message, a match request) is deleted with
  their account (ADR 0020), so a notification about it has nothing left to open.
- **No text column (B3):** the text is written when the list is read, from the kind, the
  actor's current username, `count` and `subject` (`domain::parts`). A renamed user shows the new
  name.
  The wording follows `design/copy.md` (NOTIFICATIONS, #56 question 30), for example "Match
  request from {name}" and "Your review was removed because it broke the community rules.",
  followed by moderation's reason. The answer has the text also in runs (`parts`), with the key
  part marked.
- **A snapshot of the subject (B3, changed by BG-SOC-07):** the events carry no names (section 3),
  so when a notice is made the service asks the `NoticeSubjects` port once per event what the
  room, night, event, review or list is called and keeps that in `subject`, with the film and its
  poster. The list read stays one query plus identity, a removed or cancelled thing still has a
  name, and the recipient could see the name at that moment. The cost: a later rename does not
  reach an older notice. Older rows and failed lookups have no subject and read with a generic
  text ("a room", "a Movie Night").
- **The actor's photo (#485):** unlike the subject, the photo is not kept: every list read and
  live notice asks the `NotificationPhotos` port for the `photo_version` the reader may see now
  (profile's lobby rule: privacy, blocks, suspension), so a photo hidden later is not shown. A
  page names at most 20 users; a failed lookup sends the notices with initials.
- **No IP, no message body:** a notification stores ids, the removal reason the author must see
  and the subject's name and poster (NFR-12).

## 2. Creating one (UC-12.1)

`NotificationService::handle_event(&DomainEvent)` is called by `services/api` from its own
event subscription. For each recipient:

1. **Who caused it (FR-12.5):** skip when the actor is suspended
   (`policy.is_suspended`) or blocked with the recipient (`policy.is_blocked`). An actor never
   notifies themselves.
2. **Store (FR-12.6, FR-12.7):** insert with `ON CONFLICT (recipient_id, event_key) WHERE
read_at IS NULL`. A partial unique index allows one unread row per key:
   - `direct_message`: the conflict adds 1 to `count`, moves `updated_at` and sets `source`,
     unless `source` is already this message (the same event twice). After the notification is
     read, the next message starts a new one.
   - `content_removed`: a different `detail` replaces the unread notice's reason, subject and
     poster and moves `updated_at`, so a second removal after a restore names its own reason
     (#465); the same reason again changes nothing (the same event twice). The live frame is
     `notification.updated`; `count` stays 1. Only the reason stored now is compared: if the
     first removal were delivered again after the second, its old reason would come back. The
     in-process bus delivers every event once, so this cannot happen today; a bus that
     redelivers would need the event's own id in this check.
   - Every other kind: the conflict does nothing. An event without its own id (an
     appointment, a screening notice) that repeats while the first notification is unread is
     the same news; once read, a new one is created. This is intended: a second
     `night_changed` or `vote_reminder` for the same night while the first is unread adds no
     row, sends no live frame and does not move the time. `ScreeningNotice` has no id of its
     own, so a second change cannot be told apart from the same event delivered twice
     (FR-12.6), and the notice only opens the night, which shows its current time. Moving
     `updated_at` like `direct_message` would need an id in the event.
3. **Deliver (FR-12.3):** after the insert, publish to `Topic::User(recipient)`:
   `notification.created` (or `notification.updated` when combined or refreshed) with
   `{ "notification": NotificationView, "unread": n }`. An offline user finds it in the list.

A lagged subscription loses the events it missed (logged). The in-process bus has no outbox;
delivery of the action itself never depends on it. A missed `RoomMemberLeft`,
`RoomMemberRemoved` or `RoomClosed` leaves a former member the room's old notices until the
90-day clean-up. They carry no room content and the room checks membership when opened, so the
risk is low (SEC-NOTIF-02).

## 3. Kinds and their events (B1, B4)

| Kind                               | Event                                         | Recipient         | Actor       | Target                       | `event_key`                   |
| ---------------------------------- | --------------------------------------------- | ----------------- | ----------- | ---------------------------- | ----------------------------- |
| `match_requested`                  | `MatchRequested { requester, target }`        | `target`          | `requester` | user `requester`             | `match_requested:<requester>` |
| `match_approved`                   | `MatchApproved { a, b }`                      | `a` (asked first) | `b`         | user `b`                     | `match_approved:<b>`          |
| `direct_message`                   | **new** `DirectMessageSent`                   | `recipient`       | `author`    | conversation `room`          | `direct_message:<room>`       |
| `room_moderator`                   | `RoomModeratorAppointed { room, user }`       | `user`            | none        | room                         | `room_moderator:<room>`       |
| `removed_from_room`                | `RoomMemberRemoved { room, user }`            | `user`            | none        | room                         | `removed_from_room:<room>`    |
| `content_removed`                  | `ContentRemoved { author, kind, id, reason }` | `author`          | none        | the content                  | `content_removed:<kind>:<id>` |
| `night_created` … `event_reminder` | **new** `ScreeningNotice`                     | `recipients`      | none        | `movie_night` / `film_event` | `<kind>:<target>`             |

New kernel variants (free under ADR 0016):

```rust
/// `author` sent `message` in the private conversation `room` to `recipient` (FR-11.12).
/// Published with `MessageSent`; for the notification (FR-12.1, FR-12.7).
DirectMessageSent { room: RoomId, message: MessageId, author: UserId, recipient: UserId },
/// Screenings design J2, unchanged: a Movie Night or Film Event notice for `recipients`.
ScreeningNotice { kind: &'static str, room: RoomId, target: Uuid, recipients: Vec<UserId> },
```

- **B1:** chat publishes `DirectMessageSent` for a `Direct` room, so `notification` (layer 3)
  never asks `chat` (layer 4) who is in a room. Room messages create no notification (FR-11.14).
- **B4:** `ScreeningNotice` kinds `night_*` link to a `movie_night`, `event_*` to a
  `film_event`; an unknown kind is logged and ignored. Proposed, added when their owners agree:
  verification decisions (FR-03.3, FR-03.5; @Ysk18, verified accounts V10; added in #216),
  "your report was reviewed" (FR-15.8; @itu-itis23-ciftcia22; agreed in the moderation
  decisions design, section 5, and added: `report_reviewed`, target `report`), release
  reminders (FR-06.7;
  @akifdundar; agreed in #220 and added: `release_reminder`, target `film`, through the
  `ReleaseWatchers` port), spoiler marks (FR-11.17; @tahacali; added: `spoiler_marked`, target
  `room`, one per message, deleted while unread when the mark is removed).
- **For the kernel owners:** `ScreeningNotice.kind` is a `&'static str` (screenings J2 as
  agreed), so a typo in screenings only shows as a warning in the log here. A small
  `kernel::ScreeningNoticeKind` enum would catch it at compile time; worth doing before more
  kinds are added.
- **Room names are not in the events;** the service asks for them when it makes the notice (B3).

## 4. Hiding (FR-12.5, B2)

- **Blocks and suspensions, on every read:** the list, the unread count and `mark_read` leave
  out notifications whose actor is in `policy.blocked_with(recipient)` or suspended now
  (`policy.suspended_now()`, as SEC-03 does for reviews). A block is a security rule, so it
  never depends on an event; the rows stay and come back when the block or the suspension
  ends. Tests: `tests/blocks.rs`.
- **Rooms and removed content, through events:** `RoomMemberLeft` and `RoomMemberRemoved`
  delete the user's notifications with that `room_id` (the removal notice itself has no
  `room_id`, so it stays); `RoomClosed` deletes every notification of the room;
  `ContentRemoved` deletes the notifications whose target is that content. A missed event
  leaves a stale notification whose link answers "not found", because every target checks
  access itself; it shows nothing the recipient did not already receive.
- **`ContentRemoved` has no publisher yet:** moderation does not publish it on `develop` today,
  so `content_removed` notices and the rule above run only in tests until it does (#124).

## 5. Reading (UC-12.2, FR-12.4)

| Route                                | Does                                                                                                       |
| ------------------------------------ | ---------------------------------------------------------------------------------------------------------- |
| `GET /api/notifications?page=`       | 20 per page (`page` 1 to 1000, default 1), newest `updated_at` first, with `page`, `has_more` and `unread` |
| `GET /api/notifications?unread=true` | the same, only the unread ones (the web page's "Unread" tab, section 8)                                    |
| `GET /api/notifications/unread`      | `{ "unread": n }` for the bell                                                                             |
| `POST /api/notifications/{id}/read`  | `204`; someone else's or a hidden id is `404`                                                              |
| `POST /api/notifications/read-all`   | `204`                                                                                                      |

Pages are offsets over `updated_at DESC`. A combined message notice that moves to the top
shifts the later pages by one, so a client that loads the next page afterwards can see a row
twice or miss one. Accepted for now: clients key rows by `id`, and a reload starts from page 1.
Pages start at 1 and answer `has_more`, like every other list of the API (`docs/api.md`, changed
on 2026-12-04; it was `page` from 0 without `has_more`). A keyset cursor
(`before=<updated_at, id>`) replaces it if a client scrolls endlessly.

The Unread filter (`?unread=true`) shifts more: every row the user opens leaves the filter, so
after opening k rows "Load more" skips k unread rows. Accepted for now (a reload shows them, and
20 rows per page cover most users); the keyset cursor above closes it too.

Marking read publishes `notification.read` `{ "id": <id or null for all>, "unread": n }` to
every connection of the user, the one that marked it included, so every bell follows (FR-12.9).
The frame can arrive before the answer to the `POST`, so a client sets the counter from the
frame or from `GET /api/notifications/unread`, and never lowers it by one. The frame data are schemas in the
contract: `NotificationFrame { notification, unread }` for `notification.created` and
`.updated`, `NotificationReadFrame { id, unread }` for `notification.read`. `NotificationView`:
`{ id, kind, text, actor: { id, username, verified } | null, target_kind, target_id,
room | null, count, read, time }`.

## 6. Clean-up (FR-12.8)

`NotificationService::delete_older_than(now)` deletes notifications whose `updated_at` is more
than 90 days before `now`; the hourly job in `services/api` calls it.

## 7. Abuse (`/CLAUDE.md`)

Users never create notifications directly: every one comes from an action that has its own
limit (30 messages a minute, 30 match requests a day with #94, moderation). A busy conversation is one
notification with a counter, lists are paged, and rows expire after 90 days.

## 8. The web bell (added 2026-12-02)

FR-12.9 on the web, `apps/web/src/features/notification/` (W-NOTIF-01, W-NOTIF-02). Decided by
@tahacali:

- **The bell** in the header shows the unread counter (also in the tab title, "(3) Solaris"),
  and opens the latest five with "Mark all as read" and "See all" (arrow keys move, Esc closes
  and returns focus). A notification arriving live raises the counter and shows a toast for
  6 s, paused while hovered or focused.
- **The page** `/notifications` groups rows under Today, This week and Earlier, with All and
  Unread tabs (`?filter=unread`, served by `?unread=true`, not filtered in the browser) and
  pages of 20.
- **Rows open the target's own page** and mark it read. The design's preview panel (the target
  beside the list) needs every area's data and comes later. Links: match requests
  `/twins?tab=requests`, accepted matches `/twins?tab=matches`, messages and room moderator
  `/rooms/{id}`, screening notices `/movie-nights/{id}` and `/film-events/{id}`. A removal
  (`removed_from_room`, `content_removed`) opens nothing.
- **Live** through the web app's one connection (`src/api/live.ts`): the bell and the page
  follow `notification.*` frames; when the connection opens, the counter and the first page are
  read again. The counter is one store shared by the bell, the toast and the page.

## 9. The app (added 2026-12-04)

FR-12.3 and FR-12.9 in the Flutter app, `apps/mobile/lib/features/notification/` (M-NOTIF-01,
M-NOTIF-02, WBS-12.3). Decided by @tahacali:

- **One `NotificationCenter`** in `AppScope` holds the unread counter for the bell, the banner
  and the center. It listens to the app's one live connection while the user is signed in, so
  the bell counts on every screen; the connection still closes in the background. When the
  connection opens it reads `GET /api/notifications/unread` again; signing out clears it.
- **The bell** on the tab screens shows the counter as a badge ("99+" above 99) and reads
  "Notifications, 4 unread".
- **The center** follows the app design, not the web page: no All and Unread tabs, rows under
  Today, This week and Earlier, the next 20 near the end, "Mark all as read", pull to refresh.
  Live arrivals go to the top and reads on another device follow; after a reconnect the first
  page is read again and the rows below stay. Opening a row marks it read and opens its
  target; a notice that is gone since (`404`) leaves the list.
- **Targets:** match notices open the film twins (`/twins`), messages and room moderator the
  room (`/rooms/{id}`). Movie Night and Film Event notices open nothing yet: the app shows them
  inside the room (#121) and has no page of their own. Removals open nothing, as on the web.
- **The banner** shows an arrival over every screen except the center (where the row appears
  instead): it slides down (fades with reduced motion), tapping opens the target and marks it
  read, swiping it up or 5 s hide it and keep it unread. A newer arrival replaces it.
- **Rows** show the person's initials or an icon per kind; notices carry no film, so there
  are no posters.
