# `chat` crate

Public rooms (verified users), private rooms with invite codes, room moderators, messages with spoiler tags, private messages between matches.

- **Plan:** T-11 Chat Rooms & Private Messages
- **Owner:** @tahacali
- **Layer:** 4 (see the layer graph in `/CLAUDE.md`)
- **May depend on:** `kernel`, `identity`, `moderation`, `recommender`, `notification` (read marks of message notices, BG-CHAT-14), `realtime` (already in `Cargo.toml`; do not add crates from the same or a higher layer)
- **Used by:** `screenings`

## Layout

`domain.rs` pure rules (unit tests next to them) · `store.rs` SQL on the `chat` schema only ·
`service.rs` use cases, the only door other crates use · `http.rs` routes + `ApiDoc`. Split a
file into a folder (`store/`, `http/`) when it grows; keep the four roles.

## Owns

- Schema `chat`: `rooms`, `members` (role per room), `conversations` (pair → direct room),
  `messages` (text messages and Movie Night / Film Event cards), `removals`, `invites`,
  `read_marks`, `spoiler_marks` (FR-11.17, one per message); `chat.rfc3339(timestamptz)` writes times as text. Migrations:
  `db/migrations/*_chat_*.sql`.
- Routes: `/api/rooms/*` and `/api/invites/join` (`http/`, list in the backend design, D14);
  all need login
- Jobs: the hourly job calls `retain_recent_limits` (rate-limit keys, D12)
- Events: publishes `MessageSent` (plus `DirectMessageSent` with the recipient in a private
  conversation, for `notification`; not when the recipient muted it), `RoomModeratorAppointed`,
  `RoomMemberRemoved`, `RoomMemberLeft` and `RoomClosed` (the last two for `screenings`),
  `RoomOwnerChanged` (the new owner's notice, when an owner leaves or deletes their account),
  `SpoilerMarked` and `SpoilerMarkRemoved` (the author's notice). Listens to nothing yet:
  blocks and suspensions are checked through identity on every request.
- Frames to `Topic::Room` (`service/frames.rs`, design D17; each `data` is a schema in the
  contract): `chat.message` (a `MessageView`, the same JSON as the history),
  `chat.message_deleted` and `chat.message_removed` (`MessageGoneFrame`), `chat.member_left`
  (`MemberLeftFrame` with the new `owner` when the owner left, also to the user who left, before
  their sockets leave the room),
  `chat.room_closed` (`RoomClosedFrame`), `chat.room_changed` (`RoomChangedFrame { room }`
  after a join, a room role change or a new name or description: read the room again; it names nobody, #466;
  after a new block also to the two sides' own connections for the rooms they share, SEC-CHAT-16),
  `chat.spoiler_mark` (`SpoilerMarkFrame { room, id,
marked }`). Other areas send their own frames with
  `broadcast(room, kind, data)`; `chat.*` kinds are refused there.

## Public API

- `handle_event(&DomainEvent)`: `services/api` hands it every event (`jobs::reread_blocked_rooms`);
  only `UserBlocked` does something: `chat.room_changed` to both sides for their shared rooms, so
  an open room drops what the block hides without being told why (SEC-CHAT-16).

Room contract for `screenings` (design: `docs/superpowers/specs/2026-11-16-chat-room-contract-design.md`):

- `ensure_member(user, room) -> Membership { room, kind, role }`; `NotFound` for a non-member,
  an unknown or a closed room. `RoomRole::can_moderate()` is owner or room moderator.
- `members(room)`: current members, longest-standing first.
- `post_card(author, room, RoomCard)`: a Movie Night / Film Event card in the timeline;
  idempotent, `Conflict` if the card is already in another room.
- `chat::testing` (feature `test-util`): `room`, `conversation`, `set_role`, `remove`, `close`
  for other crates' tests (rows written directly, no checks). The users must exist:
  `identity::testing::user(db)`.
- `TimelineItem.author` is `None` only for a card whose creator deleted their account.

Use cases (design: `docs/superpowers/specs/2026-11-16-chat-backend-design.md`). Every one takes
`actor: &Actor`; the routes (`http/`) only map HTTP to them:

- Rooms: `create_room`, `edit_room`, `room` (with `successor` for the owner and `other` in a
  private conversation), `public_rooms(search, page)`, `public_room` (the preview of one, for
  `GET /api/rooms/{room}/preview`), `join_public_room`, `leave_room` (ownership transfer,
  closing), `my_rooms` (unread counters, the newest item the user sees), `mark_read` (in a private
  conversation also its message notice), `set_muted`.
- `AccountDeletion::new(&chat)`: chat's part of account deletion (identity's
  `AccountDeletionStep`, ADR 0023). Holds the bus and the hub, never a `ChatService`.
- Members: `member_list`, `remove_member`, `removed_users(page)`, `lift_removal`,
  `set_room_role`, `create_invite`, `invites`, `earlier_invites` (ended in the last 30 days, at most
  20), `revoke_invite`, `join_with_code(actor, ip, code)`.
- Messages: `send` (optionally as a reply, `NewMessage.reply_to`), `history(before)`, `delete_message`; `broadcast` for other areas' live
  updates (`screenings.night_updated`).
- Live: `subscribe_rooms(actor, connection)` subscribes a new `/ws` connection to the user's
  open rooms and conversations, reading them twice so a concurrent leave is not missed.
- `MessageSource` and `RoomSource`: moderation's `ContentSource` for `Message` and `Room`,
  built with `MessageSource::new(&chat)` and registered in `services/api/src/state.rs`. Their
  `context` (BG-CHAT-16) gives staff the room and up to 10 items before and after a message,
  deleted and removed ones included; of a private conversation only the message itself.
  `restore` (an Admin's undo, SR-19) clears a message's `removed_at`, and reopens a removed
  room unless it was closed before the removal. They
  hold the pool, bus and hub, never a `ChatService` (it holds moderation: a reference cycle, dev
  log 2026-11-22).
- `ChatService::new(db, events, moderation, hub, identity, verification, recommender)`, then
  `with_photos(ChatPhotos)` (profile photos on `ChatUser`, BG-CHAT-01; `ProfileChatPhotos` in
  `services/api/src/adapters.rs`) and `with_notifications(notification)` (BG-CHAT-14).
- `rooms_of(user)` (BG-CHAT-15): the open rooms and private conversations the user can open now,
  a blocked conversation left out, at most `ROOMS_PER_USER` rooms and `CONVERSATIONS_PER_USER`
  conversations; screenings' "mine" lists.
- `SharedRooms::new(db)` (SR-20): `have_shared(a, b)`, whether two users have a private
  conversation (in any state) or share a room now; pool-only, for moderation's reporting rule
  through `services/api` (`MetInChatOrMatches`). Never behind an HTTP answer about a room.
- `RoomNames::new(db)` (BG-CHAT-17): `room_name(room)`, the name of a room in any state (`None`
  for a private conversation or an unknown room), for notification's subjects. It checks no
  membership, block or suspension and must **never back an HTTP answer**: the publishing area
  chooses who sees the notice.
- `RoomAccess::new(&chat)`: `ensure_member(user, room)` (the same answer as
  `ChatService::ensure_member`) and `broadcast(room, kind, data)` (the same function as
  `ChatService::broadcast`, `chat.*` refused), holding only the pool and the hub, for other
  areas' moderation sources (screenings' `MovieNightSource` and `FilmEventSource`).
- `chat::testing::service(db)` builds a service for other crates' tests.
- `ChatCounts::new(db)`: open public and private rooms (not closed by their last member or by moderation) for the admin statistics (conversations are not rooms); implements `identity::StatsSource`, registered in `services/api/src/state.rs` (FR-04.7, ADR 0026; `tests/counts.rs`).
- `open_conversation(actor, other)` (FR-11.12, design D16): `POST /api/conversations`; the
  pair's private conversation, created on first use, only between matches. The apps call it
  from "Message" on `C-RELATION-BUTTON` and in the matched moment (W-/M-TWINS-02).
- Spoiler marks (FR-11.17, FR-15.12, moderation contract K6; `service/spoiler_marks.rs`):
  `mark_spoiler` and `unmark_spoiler`, `PUT` and `DELETE
/api/rooms/{room}/messages/{message}/spoiler-mark`. Only the owner and room moderators, on
  someone else's text message that is not deleted or tagged by its author; never in a private
  conversation. The author never removes a mark, also as a room moderator (`Forbidden`). The view shows a marked message with `spoiler: {film: null}` and
  `spoiler_marked: true`. After each change chat counts the author's marks (`domain.rs`: one per
  room and Istanbul day, whoever marked (SR-43), 3 within 30 days, after the last closed spoiler item) and
  hands the whole set to `ModerationService::spoiler_marks`; a failure is logged and the next
  change repairs it.

## Web screens (`apps/web/src/features/chat/`)

Design: `design/web/chat.dc.html` (#56). Built: the Rooms page (`/rooms`, `/rooms/:roomId`,
W-CHAT-07) with the list, the timeline, the composer and the info pane; Discover with the
preview (`/rooms/discover`, W-CHAT-02, W-CHAT-08); New room (`/rooms/new`, W-CHAT-01); Join
with code (`/rooms/join`, W-CHAT-03). The info pane (`RoomInfo.tsx`) manages the room:
members and room moderators, removals, invite codes, leaving and renaming (W-CHAT-04,
W-CHAT-05). Report and Block (FR-02.11) use the identity area's `ReportDialog` and
`BlockDialog`: Report and Block on someone else's text message (never a card, a deleted message
or one's own; a spoiler's text is not quoted), "Report room" in the info pane for anyone but the
owner, and "Report @name" / "Block @name" in a private conversation. A block drops the author's
messages at once and shows `blockedToast`; in a conversation it goes back to `/rooms`. The owner
and room moderators get "Mark as spoiler" on someone else's untagged text message and "Remove
spoiler mark" on a marked one (FR-11.17, `W-CHAT-07.mark-spoiler`, `.unmark-spoiler`); a marked
message shows "Marked as spoiler" under the spoiler veil, and `chat.spoiler_mark` updates it live.
The app's long-press sheet has the same two actions (`M-CHAT-10.mark-spoiler`,
`.unmark-spoiler`).
`testing.ts` is the fake API the screen tests share; limits in `data.ts` mirror `domain.rs`.

## Rules for this area

- On every send: membership, block check (`identity`), `moderation.screen` (see the moderation contract; `screen_private` in a private conversation, so a flag copies nothing into the staff queue, SR-02), then store, then publish to `realtime`. Stored before delivered (reliability NFR).
- A private conversation is a room of kind `Direct` (two `Member`s, no owner, never listed), one
  per pair, opened only between users with an approved match (`recommender::are_matched`).
- Public rooms can be created only by verified users (`VerificationService::is_verified`,
  FR-03.6), and pass only to a verified member when the owner leaves; with none, the room
  becomes private (`domain::next_owner`, design D18). Rooms have at most 100 members.
- Everything a user creates again and again has a rate limit (`service/limits.rs`, D12), and
  every list is bounded or paged (D13): at most 100 open rooms and 200 private conversations per
  user (a conversation hidden by a block does not count), 10 active invite codes
  per room, removals in pages of 50. A new list or a new thing users create gets one too.
- Answers that show a user name them with `ChatUser { id, username, verified, photo_version }`
  (FR-03.4, D15, BG-CHAT-01), read once per answer with `service.people(viewer, ids)`: the photo
  follows profile's privacy rule for that viewer. A live frame goes to a whole room, so it passes
  `None` (what anyone may see). Path ids answer `404` and query values
  `422` through `http::params` (D14).
- Membership changes lock the room row first (`store::lock_room`), so the member limit and the
  ownership transfer cannot race.
- Blocks and suspensions (FR-02.6, FR-02.10, FR-11.9, FR-11.12, FR-11.13): every history and
  unread counter leaves out `hidden_authors(actor)`; `ensure_member` answers `NotFound` for a
  private conversation while its two members are blocked with each other; a new message is
  pushed with `push_except`, skipping the members blocked with its author or with the author it
  quotes. In a group room the owner and the room moderators are the exception (SR-16,
  `ChatService::visibility`): they get every member's messages (history, unread counter, and
  live on `Topic::User` through `push_to_room_staff`) and can reply to them. Only the authors
  _they_ blocked (`AccessPolicy::blocks_of`, one direction) carry `from_blocked`, which both apps
  show collapsed ("Message from a blocked user · Show") with the message's actions; a member who
  blocked them comes unmarked, so nothing tells them they were blocked (SEC-WEB-05). The room
  list's preview (`my_rooms`) skips the authors they blocked, never a member who blocked them. The block
  confirmation says so (`copy.md`). Suspended users stay hidden. Tests: `tests/blocks.rs`,
  `tests/replies.rs`.
- Replies (BG-CHAT-11): `TimelineItem.reply` is the quoted row as stored; only `ReplyView::new`
  decides what a reader sees of it, so every answer with a quote passes the reader's
  `hidden_authors`. A refused reply has one text for every reason: it must not tell that a message
  exists which the sender cannot see.
- The room contract is used by `screenings` (critical path R-07): changing it needs the screenings owner's review.

## Using identity

Contract defined in `docs/superpowers/specs/2026-11-07-identity-auth-design.md` (§10–11, §20);
available once identity's auth-core is on `develop`.

- Handlers take `actor: kernel::Actor` (login required; add `security(("bearer" = []))` to the
  `#[utoipa::path]`) or `actor: Option<Actor>` (anonymous allowed). Never parse tokens.
- Reference users only by `UserId` (`REFERENCES identity.users(id)`); usernames can change.
- Tests: create users with `identity::testing::user(db)` (a row, no password), or
  `register_and_verify` when the test needs tokens (dev-dependency
  `identity = { workspace = true, features = ["test-util"] }`).
- Every user column references `identity.users(id)` (ADR 0020; table in the backend design,
  D11). The user's own data is `CASCADE`; a card's author and `removed_by`, `created_by`,
  `deleted_by` are `SET NULL` (`removed_by` with the snapshot `removed_by_name`, which the removed
  users list shows). A new user column chooses one in the migration that adds it.
  Account deletion calls chat first: `AccountDeletion` (`service/deletion.rs`) is identity's
  `AccountDeletionStep` (ADR 0023), registered in `services/api/src/state.rs`. In the
  deletion's transaction it leaves every group room through `leave_locked` (the core of
  `leave_room`: hand-over, closing) and closes the user's private conversations, which then
  answer `NotFound` to the other side; frames and events go out after the commit. Change the
  leave rule in `leave_locked` only (`tests/account_deletion.rs`).
- DMs, invites and room joins: `policy.ensure_not_blocked(a, b)` first (`NotFound` when
  blocked). Filter messages with `policy.blocked_with(viewer)`. Until identity's authz-policy
  lands these answer "not blocked"; keep the calls.
- `/ws`: see `crates/realtime/CLAUDE.md` (ticket handshake, close codes, `SessionsRevoked`).

## Mobile screens (`apps/mobile/lib/features/chat/`)

Design: `design/mobile/chat.dc.html`. Built: the Rooms tab (`/rooms`, M-CHAT-01), Discover with
the preview sheet (`/rooms/discover`, M-CHAT-02, M-CHAT-03), New room (`/rooms/new`,
M-CHAT-04), Join with code (`/rooms/join`, M-CHAT-06) and the room or private conversation
(`/rooms/:id`, M-CHAT-10, M-CHAT-09), Room info with editing and leaving
(`/rooms/:id/info`, M-CHAT-07), Members (`/rooms/:id/members`, M-CHAT-08), Removed users
(`/rooms/:id/removed`, M-CHAT-08.removed-users) and Invite codes with the system share sheet
(`/rooms/:id/invites`, M-CHAT-05, `share_plus`). Live (`LiveUpdates`): the room applies the
five frames, shows "Reconnecting…" and "Back online, {n} new messages" and catches up over
REST; frames that deleted or removed a message also correct every page read later; the Rooms
list reloads at most every 0.5 s. Report and Block (FR-02.11) use the safety area's sheets:
"Report message" and "Block @name" in the long-press sheet of someone else's text message,
"Report room" in Room info for anyone but the owner, and the conversation header's ⋯
(`SafetyMenuButton`, "Report @name", "Block @name"). A block drops the author's messages at
once; in a conversation it goes back to the Rooms tab. Limits in
`chat_data.dart` mirror `domain.rs`, and `leaveText` names the server's `successor` (`next_owner`, design D18); the tests share the
fake API in `test/features/chat/chat_kit.dart`.
