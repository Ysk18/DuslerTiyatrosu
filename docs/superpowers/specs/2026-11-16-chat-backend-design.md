# Chat backend design

- **Date:** 2026-11-16
- **Author:** @tahacali (chat owner)
- **Plan:** WBS-11.1 (Chat API), FR-11.1–FR-11.15
- **Builds on:** the room contract (`2026-11-16-chat-room-contract-design.md`, #57) and the
  realtime hub (#58)
- **Reviewers:** @eemreyazc (architecture, security), @itu-itis23-ciftcia22 (moderation sources,
  room contract users)

## 1. What this task delivers

The chat use cases as `ChatService` methods, tested against a real database: rooms, membership,
room roles, invite codes, messages, history and unread counters. They publish to the realtime hub
and to the event bus. The HTTP routes need identity's `Actor` extractor (auth-core) and follow
in their own part, as for `profile` (#54).

| Part               | Requirements                                                                                                              |
| ------------------ | ------------------------------------------------------------------------------------------------------------------------- |
| Rooms              | FR-11.1 create, FR-11.2 public list and join, FR-11.6 edit, FR-11.7 leave and ownership transfer, "my rooms" for FR-11.16 |
| Members            | FR-11.4 room limit, FR-11.5 removal and lifting it, FR-11.6 room moderators, FR-11.3 invite codes                         |
| Messages           | FR-11.8 send, FR-11.9 history, FR-11.10 delete, FR-11.11 spoiler tag, FR-11.14 unread counters                            |
| Moderation sources | `ContentSource` for `Message` and `Room` (moderation contract K5)                                                         |

Private conversations (`open_conversation`, FR-11.12) are D16, added after the routes. The spoiler mark of room moderators and the film position wait for the decision in #59.

## 2. Decisions

**D1. Identity rules that are not on `develop` yet.** Every use case takes `actor: &Actor`, so
the routes only add the extractor. Until identity offers them:

- _Public rooms (FR-03.6):_ only verified users may create one. Until verified accounts (#66)
  were on `develop`, `create_room` refused every public room (fail closed). Since the routes
  (D14) it asks `VerificationService::is_verified` and refuses the others with `Forbidden`.
- _Blocks and suspensions (FR-02.6, FR-02.10, FR-11.9, FR-11.12, FR-11.13):_ since #135 the
  history and the unread counters leave out users blocked with the reader and (except for
  Moderators and Admins) suspended users; a private conversation is `NotFound` and missing from
  the list while a block exists; a message is not delivered live to members blocked with its
  author. Nothing is deleted. Tests: `tests/blocks.rs` (SEC-CHAT-08).

**D2. One room lock for membership changes.** Join, leave, removal and role changes run in one
transaction that first locks the room row (`SELECT … FOR UPDATE`). The 100-member limit
(FR-11.4), the ownership transfer (FR-11.7) and closing the room cannot race: the 101st join
waits for the 100th and then sees a full room.

**D3. Removals are rows.** Removing a member deletes the membership and adds `chat.removals`.
A removed user cannot join again, through the public list or a code, until the owner or a room
moderator lifts the removal (FR-11.5). With a code they get "invalid invite code", the same as a
wrong code (design question 29: they do not learn that they were removed).

**D4. Invite codes.** 8 characters from a 32-character alphabet without look-alikes (no `0`, `O`,
`1`, `I`), from the operating system's random source (`getrandom`), about 40 bits. Valid for 7
days, revocable, entered case-insensitively. Guessing is limited by the API rate limits
(identity); a code only lets the user join the room and is never shown to non-members.

**D5. One timeline.** Text messages and cards share `chat.messages`. A page holds the 50 newest
items before a cursor (the id of the last item seen), newest first (FR-11.9). A deleted message
stays as "message deleted" without its text (FR-11.10); a message removed by moderation is
missing for members and shown to Moderators and Admins with `removed: true` (FR-15.6).

**D6. Store, then deliver.** Sending stores the message, then publishes
`DomainEvent::MessageSent` and the frame `chat.message` to `Topic::Room(room)`. Joining and
leaving subscribe and unsubscribe the user's open connections (`hub.join_room` /
`hub.leave_room`), so a member who leaves stops receiving the room at once (FR-11.5).

| Frame `type`           | When                                                                         | `data`            |
| ---------------------- | ---------------------------------------------------------------------------- | ----------------- |
| `chat.message`         | a message or a card is added                                                 | the timeline item |
| `chat.message_deleted` | a message is deleted                                                         | `{ room, id }`    |
| `chat.member_left`     | a member leaves or is removed                                                | `{ room, user }`  |
| `chat.message_removed` | moderation removes a message                                                 | `{ room, id }`    |
| `chat.room_closed`     | moderation removes the room                                                  | `{ room }`        |
| `chat.room_changed`    | a join, a role change, an edit; a block (to its two sides only, SEC-CHAT-16) | `{ room }`        |

**D7. Unread counters.** `chat.read_marks` keeps, per member and room, when they last opened
it. Unread messages are the other members' visible messages after that time, or after joining
if the room was never opened (FR-11.14).

**D8. New events for notifications.** FR-12.1 notifies a user who is appointed as a room
moderator or removed from a room. `notification` cannot ask `chat` (it is below it), so chat
publishes `RoomModeratorAppointed { room, user }` and `RoomMemberRemoved { room, user }`, two
new kernel variants (free under ADR 0016).

**D8b. Events for screenings** (asked on #57 and #60). `RoomMemberLeft { room, user }` when a
member leaves on their own and `RoomClosed { room }` when the last member leaves or moderation
removes the room, so `screenings` takes the user out of the room's open nights and events or
cancels them. Two more free kernel variants. `ChatService::broadcast(room, kind, data)` sends
`screenings` frames to the room; `chat.*` kinds are refused, so no area can fake a chat frame.

**D9. Times as text.** The workspace has no date crate yet (auth-core adds `time`), so times are
returned as RFC 3339 UTC text written by PostgreSQL, as `profile` does for dates.

**D10. Wiring.** `ChatService::new(db, events, moderation, hub, identity, verification,
recommender)`. `chat::testing::service(db)`
builds one with a fresh bus, an empty filter and a new hub for other crates' tests.
`services/api/src/state.rs` passes the shared ones and registers the two moderation sources.
The sources hold the pool, the bus and the hub, not a `ChatService`: that holds moderation, and
the cycle kept the whole state alive (dev log 2026-11-22).

**D11. User keys (ADR 0020).** Added after #60 in `*_chat_add_user_keys.sql`, for this design's
columns and the room contract's:

| Column                                                                                              | On account deletion | Why                                                                                                                                    |
| --------------------------------------------------------------------------------------------------- | ------------------- | -------------------------------------------------------------------------------------------------------------------------------------- |
| `members.user_id`, `read_marks.user_id`, `removals.user_id`, `conversations.user_low` / `user_high` | `CASCADE`           | the user's own data                                                                                                                    |
| `messages.author_id` (text messages only)                                                           | `CASCADE`           | the user's own data (`db/CLAUDE.md`)                                                                                                   |
| `messages.card_author_id` (cards only)                                                              | `SET NULL`          | the night or event stays for the other participants (screenings design), so its card stays; `TimelineItem.author` is `None`            |
| `removals.removed_by`, `invites.created_by`, `messages.deleted_by`                                  | `SET NULL`          | the removal, the invite and the deletion stay; chat shows none of these names, so no `<column>_name` snapshot until a screen shows one |

Every key column has an index. Tests create users with `identity::testing::user(db)`. Open until
identity's account deletion step calls chat before the cascade (proposed on #67): a room whose
owner deletes their account keeps no owner (FR-11.7), and a private conversation keeps its other
side. Both are ignored tests in `tests/account_deletion.rs`.

## 3. Routes (added 2026-11-28)

The routes part (`feat/chat-routes`) adds the HTTP routes and the rules they need. Decided by
@tahacali (K1–K8, 2026-11-22 and 2026-11-28).

**D12. Rate limits.** On identity's shared limiter (ADR 0021), in memory per API instance, keyed
by user id and checked before any other work. A refusal is `429` with `Retry-After` and is not
counted. The hourly job forgets idle keys (`ChatService::retain_recent_limits`).

| Use case                         | Limit                                                  | Why                                                           |
| -------------------------------- | ------------------------------------------------------ | ------------------------------------------------------------- |
| `send`                           | 30 messages a minute per user                          | enough for a fast Movie Night chat, stops a flood             |
| `create_room`                    | 10 rooms a day per user                                | nobody needs more                                             |
| `create_invite`                  | 20 codes a day per user                                | codes are valid for 7 days                                    |
| `join_public_room`               | 30 joins an hour per user                              | a join and leave loop would flood every member with frames    |
| `join_with_code`                 | 10 wrong codes an hour per user; 30 wrong codes per IP | guessing a 40-bit code is hopeless, a typo never stops a user |
| `mark_spoiler`, `unmark_spoiler` | 30 an hour per user, both together                     | each brings the author a notice and the room a frame          |
| `edit_room`                      | 20 edits an hour per user                              | each change sends the room `chat.room_changed` (#466)         |
| `set_room_role`                  | 30 role changes an hour per user                       | each change sends the room `chat.room_changed` (#466)         |

Only wrong codes count, per user and per IP: each attempt is counted before the lookup and given
back when the code was valid (`check` first, `refund` after), so attempts at the same time cannot
overshoot the limit (SR-46). A user who mistypes or joins several rooms is never stopped by it,
and the users behind one shared address all get in (SR-48); the per-IP rule stops one person
with many accounts. `join_with_code` takes the caller's address
(`identity::ClientIp`).

**D13. Bounded lists.** Every list chat answers is bounded or paged (`CLAUDE.md`, "Abuse"):

- A user is in at most **100 open rooms** (public and private). Creating a room, joining a
  public room and joining with a code answer `409 conflict` ("leave one first") at the limit.
  Private conversations do not count (SR-44, #297): they have their own limit of 200 (D16), so
  "my rooms" holds at most 300 rows (`store::my_rooms` stops there). The check runs under an advisory lock per user
  (`store::lock_rooms_of`, taken after the room lock), so parallel joins cannot both pass. A
  closed room does not count.
- A room has at most **10 active invite codes**; the 11th answers `409` ("revoke one first").
  The count and the insert run under the room lock.
- A public room **search** has at most 100 characters, as the catalogue's (SEC-CAT-02).
- **Removals** come in pages of 50, newest first. Members (100), public rooms (pages of 20) and
  the history (pages of 50) were bounded already.

What a user at the room limit sees when a match opens a conversation: D16.

**D14. Routes and parameters.** Every route needs login (`actor: Actor`, `security(("bearer"
= []))`) and only maps HTTP to one use case:

| Route                                                              | Use case                                      |
| ------------------------------------------------------------------ | --------------------------------------------- |
| `POST /api/rooms` → `201`                                          | `create_room` (answers the room)              |
| `GET /api/rooms/mine`, `GET /api/rooms/public?search&page`         | `my_rooms`, `public_rooms`                    |
| `GET`, `PATCH /api/rooms/{room}`                                   | `room`, `edit_room`                           |
| `POST /api/rooms/{room}/join`, `/leave`, `/read`                   | `join_public_room`, `leave_room`, `mark_read` |
| `GET /api/rooms/{room}/members`, `DELETE …/members/{user}`         | `member_list`, `remove_member`                |
| `PUT /api/rooms/{room}/members/{user}/role`                        | `set_room_role`                               |
| `GET /api/rooms/{room}/removals?page`, `DELETE …/removals/{user}`  | `removed_users`, `lift_removal`               |
| `POST`, `GET /api/rooms/{room}/invites`, `DELETE …/invites/{code}` | `create_invite`, `invites`, `revoke_invite`   |
| `POST /api/invites/join` `{ "code" }`                              | `join_with_code`                              |
| `GET /api/rooms/{room}/messages?before`, `POST` → `201`            | `history`, `send`                             |
| `DELETE /api/rooms/{room}/messages/{message}`                      | `delete_message`                              |
| `PUT`/`DELETE /api/rooms/{room}/messages/{message}/spoiler-mark`   | `mark_spoiler`, `unmark_spoiler` (FR-11.17)   |

Path and query parameters answer in the error contract, as `moderation`'s routes do
(`Result<Path<_>, PathRejection>`): a malformed id in the path is `404 not_found`, the same
answer as an id that does not exist, and a wrong query value is `422 validation` with a fixed
message that never quotes the value. The helpers live in `chat::http::params`; a kernel
extractor would need an ADR (ADR 0016) and can come when a third area needs one.

**D15. Names with the blue tick.** FR-03.4 (#82) shows the blue tick wherever a name is shown,
so the answers name users as `ChatUser { id, username, verified }`, like screenings'
`ScreeningUser`: message authors, members, removed users, the owner in the public list and the
other side of a private conversation. Each answer reads the names and ticks once
(`identity.usernames`, `VerificationService::is_verified`). A user whose account goes while the
answer is built is left out of a list, or shown as `null`. The live `chat.message` names its
author the same way (D17).

**D16. Private conversations (added 2026-12-02).** Decided by @tahacali:

- **Opened on "Message", not at the match.** `open_conversation(actor, other)` answers the pair's
  conversation, or creates it with both users as members, the first time either of them presses
  "Message" (`POST /api/conversations {user_id}`: `200`, new or existing: the generated app client
  accepts one success code per operation). Nobody gets an
  empty conversation, and no room slot is used without a choice.
- **Only between matches.** `recommender::are_matched` (chat depends on `recommender`, a lower
  layer; `ChatService::new` takes it). An unknown, suspended, blocked (`ensure_not_blocked`,
  `Ok` until authz-policy) or unmatched user is `404`, so the answer never says which. Yourself
  is `422`. A match ending does not close the conversation: there is no unmatch yet.
- **Conversations have their own limit (D13, changed 2026-12-22 for SR-44, #297).** A match can
  open a conversation without the other side's choice, and a conversation cannot be left, so
  conversations never use up the 100 rooms. A user has at most 200 open conversations
  (`CONVERSATIONS_PER_USER`), counted on both sides; one hidden by a block does not count, so
  blocking frees a place. When either is at the limit, both sides get the same `409`: "A private
  conversation can't be opened while one of you has 200 conversations." It tells only that one
  list is full. An existing conversation always opens. Residual: 200 matches the user accepted
  can still fill the conversations, never the rooms.
- **Races.** The two users' room locks (`lock_rooms_of`) are taken in the pair's order, so two
  openings cannot deadlock, and the pair is looked up again under them; `chat.conversations`
  keeps one room per pair. No room lock is taken.
- **No rate limit:** one conversation per pair, and pairs need a match, which has its own daily
  limit (#94). Both users' open sockets join the new room at once (`Hub::join_room`), so the
  first message arrives live.

`MessageView` is flat: `kind` (`text`, `deleted`, `card`) with `body`, `spoiler` and `card`
present when they apply. It is the same JSON as the `chat.message` frame, and the Dart client
generator cannot read the `oneOf` inside an `allOf` that a flattened tagged enum produces.

**D17. Live frames (added 2026-12-02).** Decided by @tahacali for the web client's live
updates:

- **`chat.message` carries a `MessageView`**, the same JSON as a message of the history, with
  the author as `ChatUser` (D15). Before, it carried the `TimelineItem` with a bare user id: a
  client could not show the name or the blue tick of a new member's first message without
  reloading. Sending reads the author's name once (`people`, two lookups); if that fails the
  message is stored and not sent live, and clients see it when they reload (D6).
- **The one who leaves is told too.** `leave_room` and `remove_member` send `chat.member_left`
  before the user's sockets leave the room (`Hub::leave_room`), so their other devices and a
  removed user's open page learn it at once. Nothing more reaches them after it (SEC-CHAT-01).
- **Every frame's data is a schema in the contract**, listed in chat's `ApiDoc`
  (`service/frames.rs`), so the web and Flutter clients use generated types:

  | `type`                 | `data`             |
  | ---------------------- | ------------------ |
  | `chat.message`         | `MessageView`      |
  | `chat.message_deleted` | `MessageGoneFrame` |
  | `chat.message_removed` | `MessageGoneFrame` |
  | `chat.member_left`     | `MemberLeftFrame`  |
  | `chat.room_closed`     | `RoomClosedFrame`  |
  | `chat.room_changed`    | `RoomChangedFrame` |

  `screenings.night_updated` is screenings' frame, sent through `broadcast`.

**D18. Who inherits a room (added 2026-12-22, SR-41 #294, SR-42 #295).** Decided by @tahacali:

- When the owner leaves or deletes their account, the room moderators come first, then the other
  members, longest-standing first (FR-11.7).
- A **public room passes only to a verified member**: the blue tick is what lets a room be public
  (FR-03.6). With no verified member left, the room **becomes private** and passes by the same
  order: it leaves Discover and is joined only with an invite code.
- One rule, `domain::next_owner`, used by `leave_locked` (leave and account deletion) and by the
  successor the owner is shown (`RoomDetails.successor`, BG-CHAT-05). The candidates' blue
  ticks are read with `VerificationService::is_verified_on` on the connection that holds the
  room lock: leave, account deletion (inside identity's transaction) and an Admin's restore all
  hold one, and asking through the pool would take a second (#442 review, `tests/pool.rs`).
- Not changed: a revoked account keeps the public rooms it owns (verified accounts design,
  FR-03.5).
- **Added 2026-12-24 (#516, rest of SR-42, SEC-CHAT-15):** a suspended member never inherits; the
  candidates' suspensions are read with `AccessPolicy::suspended_among_on` on the same
  connection. With only suspended members left, the room closes as when the last member leaves.
  A room's name and description record who last wrote them (`rooms.text_by`, with a username
  snapshot), and its moderation snapshot names that writer instead of the current owner: a
  member who inherits a room is not the author of texts they never wrote.
