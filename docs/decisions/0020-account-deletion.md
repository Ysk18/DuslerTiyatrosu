# 0020. Deleting an account removes the user row at once

- **Status:** Accepted, amended by [0023](0023-account-deletion-steps.md) (steps of other areas)
  and [0036](0036-handoff-sessions-and-deletion-cooling-off.md) (the e-mail address and username
  wait 30 days)
- **Date:** 2026-11-19
- **Deciders:** @eemreyazc (identity owner), on PR #57; requirement FR-01.19 / UC-01.6 (#67)
- **Design:** identity auth spec, section 6.1

## Context

Users must be able to delete their own account (FR-01.19, Should). Every area stores data that
belongs to a user (ratings, matches, messages, diary entries). Some areas also store records
about **other** people that must survive the deletion: a moderator's copy of reported content
and an Admin's decisions. The design in #23 listed deletion as a non-goal, so nothing in the
schema was prepared. On #44, #49 and #57 three options were discussed: mark the user deleted
and let every area clean up on an event; mark it and delete the row after 30 days; delete the
row immediately.

## Decision

- Deleting an account deletes the `identity.users` row **immediately**, in one transaction.
  There is no grace period, no "deleted" flag and no clean-up event.
- Every column that holds the user's own data references `identity.users(id)` with
  `ON DELETE CASCADE` and has an index, so the database removes the user's data in every area in
  the same statement (`db/CLAUDE.md`).
- A column that records what the user did to someone else (moderation report snapshots,
  `decided_by`, `revoked_by`, `suspended_by`, `lifted_by`, `changed_by`) is nullable,
  `ON DELETE SET NULL`, and keeps a `<column>_name` snapshot of the username. Such records read
  "<name> (deleted)".
- An account with the Admin role cannot be deleted; another Admin removes the role first.
- The user confirms with their password, or their username when the account has no password.
  Attempts are rate limited (5 per 15 minutes per user). The user's sessions end and
  `SessionsRevoked` is published after commit, so open sockets close.

## Consequences

- One place does the work (the database); no area can forget to clean up.
- Every new migration must choose `CASCADE` or `SET NULL` + snapshot for each user column, and
  index it. Reviews of `db/` check this.
- A deleted account cannot be restored, and its e-mail address and username are free at once.
- Areas whose rows must outlive their author (chat room ownership, FR-11.7) design that
  themselves with `SET NULL`; a cascade would delete the shared resource.

## Alternatives considered

- **Soft delete + an event per area:** every area needs a handler and a test, and a missed
  handler leaves personal data behind.
- **Soft delete, hard delete after 30 days (#57):** keeps message context for a while, but needs
  a "deleted" state in every read path and a job, for little product value.
- **`CASCADE` everywhere, including records about others:** a user could erase the evidence of a
  report against them by deleting their account.
