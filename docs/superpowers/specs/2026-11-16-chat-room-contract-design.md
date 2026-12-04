# Chat room contract design

- **Date:** 2026-11-16
- **Author:** @tahacali (chat owner)
- **Plan:** WBS-16.6 (room API contract), first part of WBS-11.1; risk R-07 (critical path)
- **Requirements:** FR-11.1–FR-11.6, FR-11.12, FR-11.15, FR-13.1, FR-13.2, FR-13.10–FR-13.12,
  FR-14.1, FR-14.6, FR-14.7
- **Reviewers:** @itu-itis23-ciftcia22 (screenings, the user of this contract), @eemreyazc
  (architecture)

## 1. Why a contract first

Movie Nights and Film Events live inside chat rooms (T-13, T-14), and `screenings` is the only
crate above `chat`. The plan gives `screenings` a fixed room contract so it can be built before
the chat backend is finished (R-07). This document fixes that contract. Creating rooms, joining,
invite codes, messages and the WebSocket delivery follow in the chat backend (WBS-11.1) and the
realtime hub (WBS-16.6); none of them changes the contract below.

It records three decisions:

- **C1:** a private conversation between two matched users is a room.
- **C2:** what `screenings` may ask `chat`, and what it gets back for a non-member.
- **C3:** how Movie Night and Film Event cards enter the room timeline.

## 2. Vocabulary

```rust
/// What kind of room: anyone can join a public room (FR-11.2); a private room needs an invite
/// code (FR-11.3); a direct room is the private conversation of two matched users (FR-11.12).
pub enum RoomKind { Public, Private, Direct }

/// A member's role inside one room (FR-11.6). It is separate from the platform role
/// (`kernel::Role`). Direct rooms have two `Member`s and no owner.
pub enum RoomRole { Owner, Moderator, Member }

impl RoomRole {
    /// Owner or room moderator: may change or cancel the room's Movie Nights and Film Events
    /// (FR-13.10, FR-14.6), remove members and delete messages.
    pub fn can_moderate(self) -> bool;
}

/// A user's membership of a room, as `ensure_member` returns it.
pub struct Membership { pub room: RoomId, pub kind: RoomKind, pub role: RoomRole }

/// A card in the room timeline (FR-11.15). `screenings` owns what the card shows.
pub enum RoomCard { MovieNight(MovieNightId), FilmEvent(FilmEventId) }
```

## 3. C1: a private conversation is a room

FR-13.2 lets a user plan a Movie Night in the private conversation with a match, and FR-11.15
shows its card in that conversation. If conversations had their own id, every `screenings` rule
would need two versions. Instead a conversation is a room of kind `Direct`:

- exactly two members, both `Member`, no name, no owner, no invite codes, never listed;
- one direct room per pair of users (`chat.conversations` maps the pair to its room);
- opened only between users with an approved match (`recommender::are_matched`, FR-09.5);
- hidden from both users while a block exists in either direction (FR-11.12, through
  `identity`; `ensure_member` answers `NotFound` for it while the block lasts).

So `screenings` keeps one `room: RoomId` column for nights and events in rooms and in
conversations alike. Film Events in conversations stay a design question (design PR #56,
question 3); the contract allows them, `screenings` decides.

## 4. C2: what `screenings` asks

```rust
impl ChatService {
    /// The membership of `user` in `room`. `NotFound` when the room does not exist, is closed,
    /// or `user` is not a member: for a non-member a room does not exist (FR-02.5, FR-13.11,
    /// FR-14.7). Call it on every request that reads or changes a night or an event.
    pub async fn ensure_member(&self, user: UserId, room: RoomId) -> Result<Membership, AppError>;

    /// The current members of `room`, longest-standing first. `NotFound` for an unknown or
    /// closed room. For the recipients of FR-13.12 and for checks over the whole room.
    pub async fn members(&self, room: RoomId) -> Result<Vec<UserId>, AppError>;
}
```

- `screenings` never reads `chat` tables (data ownership); these two calls are the only door.
- Membership is checked **now**, never cached: a user who leaves or is removed loses access to
  the room's nights and events with the next request (FR-11.5).
- "May change or cancel" (FR-13.10, FR-14.6) is `creator == actor || membership.role.can_moderate()`;
  the creator is `screenings` data, the role is `chat` data.
- Block rules between members (FR-13.11, FR-14.7) are checked by `screenings` through
  `identity`, as the identity contract says; `chat` does not filter `members()` by blocks,
  because the list is also used for things that are not shown to a user.

## 5. C3: cards in the timeline

```rust
impl ChatService {
    /// Adds the card of a new Movie Night or Film Event to the timeline of `room`
    /// (FR-11.15) and returns its timeline item id. `author` must be a member (`NotFound`
    /// otherwise). Posting the same card again returns the first item and adds nothing, so a
    /// retry after a failure is harmless.
    pub async fn post_card(&self, author: UserId, room: RoomId, card: RoomCard)
        -> Result<MessageId, AppError>;
}
```

- A card is a row of `chat.messages` without a text, so cards and messages share one order and
  one history page (FR-11.9, FR-11.15) and members see only their rooms' cards.
- Call it **after** the night or event is committed. If it fails, the night still exists; call
  it again (idempotent).
- A card does not publish `MessageSent`: the notification for a new night or event comes from
  `MovieNightCreated` and the Film Event events (FR-13.12, FR-14.5), not from a message.
- When the realtime hub lands, `post_card` also pushes the card to `Topic::Room(room)`;
  the signature does not change.
- The card only carries the id. The timeline API returns `{"type": "movie_night", "id": ...}` and
  the clients load the card from `screenings`, so a changed or cancelled night needs no chat
  update.

## 6. Testing helpers for other crates

Until the chat routes exist, `screenings` tests need rooms. With the dev-dependency
`chat = { workspace = true, features = ["test-util"] }`:

```rust
chat::testing::room(&chat, RoomKind::Private, owner, &[a, b]).await   // -> RoomId
chat::testing::conversation(&chat, a, b).await                        // -> RoomId (Direct)
chat::testing::set_role(&chat, room, user, RoomRole::Moderator).await
chat::testing::remove(&chat, room, user).await                        // leave or removal
chat::testing::close(&chat, room).await                               // last member left
```

They write the rows directly (no moderation, verification or match check) and are compiled only
with the feature, never in the API binary.

## 7. Schema (first migration)

```
chat.rooms          id, kind, name, description, created_at, closed_at
chat.members        room_id, user_id, role, joined_at        PK (room_id, user_id), one owner
chat.conversations  user_low, user_high, room_id             PK (user_low, user_high)
chat.messages       id, room_id, author_id, body | (card_kind, card_id), created_at
```

`members.user_id`, `messages.author_id` and the conversation users get foreign keys to
`identity.users(id) ON DELETE CASCADE` in a later migration, once identity's tables are on
`develop` (as in #44). _Update 2026-11-22:_ done in `*_chat_add_user_keys.sql` (backend design
D11). A card's author moved to `messages.card_author_id` with `ON DELETE SET NULL`, so the card
of a night stays when its creator deletes their account, and `TimelineItem.author` became
`Option<UserId>` (`None` only in that case). `chat::testing` needs existing users
(`identity::testing::user`). Invite codes, removals, spoilers, deleted and removed messages and
unread counters come with WBS-11.1 in their own migrations.

## 8. Not decided here

1. **Leaving a room while a participant** (@itu-itis23-ciftcia22): when a member leaves the room,
   should they also leave its open Movie Nights, so that FR-13.4 refreshes the suggestions? If
   yes, `chat` publishes a new `RoomMemberLeft { room, user }` event (a kernel variant, allowed
   by ADR 0016) and `screenings` handles it.
2. **Live Movie Night updates** (FR-11.13): `screenings` has no `realtime` dependency. The hub PR
   adds `ChatService::broadcast(room, kind, data)` for vote counts and the countdown, which
   checks nothing and only forwards to `Topic::Room`.
3. **Notification recipients** (FR-13.12): `notification` (layer 3) cannot ask `chat` (layer 4)
   for the members of a room. Either `screenings` puts the recipients into the event, or
   `notification` declares a `RoomMembers` port that `chat` implements. To be decided with the
   notification backend (WBS-12.1).
