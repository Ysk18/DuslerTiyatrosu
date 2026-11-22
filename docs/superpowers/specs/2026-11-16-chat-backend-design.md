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

Private conversations (`open_conversation`, FR-11.12) wait for `recommender::are_matched`
(#44). The spoiler mark of room moderators and the film position wait for the decision in #59.

## 2. Decisions

**D1. Identity rules that are not on `develop` yet.** Every use case takes `actor: &Actor`, so
the routes only add the extractor. Until identity offers them:

- _Public rooms (FR-03.6):_ only verified users may create one. There is no way to ask yet, so
  `create_room` refuses a public room (`Forbidden`). This fails closed: the rule cannot be
  forgotten when verification lands, because the refusal is the only path. Tests create public
  rooms with `chat::testing::room`.
- _Blocks (FR-02.6, FR-11.9, FR-11.12):_ the history filter and the join and invite checks are
  written as ignored tests in `tests/identity_pending.rs` and turn on with authz-policy.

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

| Frame `type`           | When                          | `data`            |
| ---------------------- | ----------------------------- | ----------------- |
| `chat.message`         | a message or a card is added  | the timeline item |
| `chat.message_deleted` | a message is deleted          | `{ room, id }`    |
| `chat.member_left`     | a member leaves or is removed | `{ room, user }`  |
| `chat.message_removed` | moderation removes a message  | `{ room, id }`    |
| `chat.room_closed`     | moderation removes the room   | `{ room }`        |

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

**D10. Wiring.** `ChatService::new(db, events, moderation, hub)`. `chat::testing::service(db)`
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
