# 0023. Account deletion runs other areas' steps in its transaction

- **Status:** Accepted
- **Date:** 2026-11-25
- **Deciders:** @eemreyazc (identity owner), proposed on #67 and promised on PR #78; @tahacali
  (chat) reviews chat's step
- **Amends:** [0020](0020-account-deletion.md) (its "Consequences" on chat room ownership)
- **Design:** identity auth spec, section 6.1; requirement FR-01.19, FR-11.7

## Context

ADR 0020 deletes the `identity.users` row at once and lets foreign keys do the rest: the user's
own data cascades, records about other people keep a name snapshot with `SET NULL`. Its
consequences say that areas whose rows must outlive their author, such as chat room ownership,
"design that themselves with `SET NULL`".

Chat showed that this is not enough. FR-01.19 says rooms the user owned "pass to another
member as when the owner leaves (FR-11.7)": the longest-standing room moderator, otherwise the
longest-standing member, becomes the owner, and a room whose last member leaves is closed. A
foreign key can delete a row or set a column to `NULL`; it cannot choose the next owner. With
only the cascade, the owner's membership row disappears and the room is left without an owner:
nobody can edit it, and moderation cannot read it for a report (`RoomSource::snapshot`
answers `NotFound`, raised on #78). A private 1:1 conversation also keeps a single member and
stays in that member's list, although its other side no longer exists. PR #78 recorded both
cases as ignored tests in `crates/chat/tests/account_deletion.rs`.

Chat sits in layer 4 and identity in layer 1, so identity cannot call chat (ADR 0003).

## Decision

- `identity` defines a port, `AccountDeletionStep`, with
  `before_delete(&self, conn: &mut PgConnection, user: UserId) -> Result<AfterCommit, AppError>`
  and a `name()` for the log. Higher areas implement it; `services/api/src/state.rs` registers
  each implementation with `IdentityService::with_deletion_step` (dependency inversion, as for
  `RelationshipLookup`). Chat is the first.
- `delete_account` runs every registered step **inside its transaction**, on its connection,
  after the user row is locked and the confirmation passed, and **before**
  `DELETE FROM identity.users`. Steps still see all of the user's rows. The steps' writes, the
  delete and the cascade commit or roll back together.
- Nothing is published inside the transaction. A step returns `AfterCommit`: a future that
  identity awaits only after the commit (after `SessionsRevoked`), in registration order. If
  the deletion rolls back, the future is dropped without running.
- A step's error rolls back the whole deletion: the account and its sessions stay, the answer
  is `500 internal`, and the user can try again. Identity logs the step's name only, never its
  error, because the error may carry personal data.
- With no step registered, deletion behaves exactly as ADR 0020 describes (identity's own tests
  run that way).
- Areas still use foreign keys for everything a key can express. A step is only for a rule a
  key cannot express. Screenings, for example, needs none (its design, A4).

## Consequences

- Room ownership passes on exactly as when the owner leaves, because chat's step reuses the
  code of `leave_room` (FR-11.7). The ownerless room of #78 cannot occur.
- A step is part of every deletion: a slow or failing step slows or blocks account deletion
  for everyone. Steps must be short, write only their own schema, and lock in a fixed order.
- The user row is locked `FOR UPDATE` before the steps run, so a step that locks other rows
  takes them after the user row. A transaction that holds one of those rows and then needs a
  key-share lock on the user row can deadlock with the deletion. In chat: the user's own
  message or read mark in one of their rooms (the `room_id` foreign key takes a key-share lock
  on the room first, the user column's then waits for the user row), or a room moderator
  removing the user, or the user removing someone, at that moment (the removal holds the room
  and records both users). PostgreSQL ends one of them; a failed deletion answers `500` and the
  user can try again. A join cannot deadlock: it is for rooms the user is not in, which the step
  does not lock.
- After-commit work runs inside the request, after the commit: it must be short and
  infallible (publishing to the bus and the hub), never a database or network call.
- The hourly clean-up of unverified accounts and the replacement of a pending registration
  run no steps: such accounts cannot log in, so they have no data in other areas.
- A step holds only what it needs (pool parts, bus, hub), never a service that holds
  `IdentityService`, so no reference cycle keeps the state alive.

## Alternatives considered

- **`SET NULL` on the owner and repair later:** a job or a read path would have to choose the
  owner, and until then the room has none (the bug of #78).
- **A `UserDeleted` event handled by chat after commit:** the hand-over would happen after the
  user is gone (who was the owner?), could fail with nothing to roll back, and ADR 0020
  rejected per-area clean-up events.
- **Chat deletes its own rows in a database trigger:** the FR-11.7 rule would exist twice, once
  in Rust and once in SQL.
- **Run the steps before the transaction, each with its own commit:** a later failure would
  leave the rooms handed over but the account still there.
