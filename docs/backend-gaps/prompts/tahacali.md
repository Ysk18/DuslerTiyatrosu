# Prompt for @tahacali: backend gaps, chat and notification

Paste everything below the line into Claude Code in the dev container, in your clone of the
repository. It is self-contained: the agent needs nothing else from you except the review.

---

You are implementing my part of the "backend gaps" round of Solaris (BLG 411E): I own `chat`, `notification` and `realtime`, and this round adds what the rebuilt chat screens and the bell need: photos, replies, muting, room details, notice subjects and posters.
The plan, the decisions and every item's exact contract, behaviour, access rule, tests and
security row are written down in `docs/backend-gaps/`; your job is to fill in the logic behind a
contract that is already in place, not to design anything.

## 0. Before you start

1. The contract stage must be merged into `feat/backend-gaps` first. Check:
   `git fetch origin && git log --oneline origin/feat/backend-gaps | grep "contract for the backend gaps"`.
   If nothing is printed, stop and tell me.
2. Read, in this order: `docs/backend-gaps/README.md` (the plan: decisions, owners, order of
   work, migrations, shared files, security register, "Contract-stage notes"), `docs/backend-gaps/chat.md`, the notification items of `docs/backend-gaps/social.md` (BG-SOC-05 handler, BG-SOC-07, BG-SOC-08, BG-SOC-09) and BG-STAFF-05 in `docs/backend-gaps/staff.md` (the port shapes chat fills in BG-CHAT-16), the root
   `CLAUDE.md`, `docs/architecture.md`, `crates/chat/CLAUDE.md`, `crates/notification/CLAUDE.md`, `services/api/CLAUDE.md` and `db/CLAUDE.md`.
3. Find what the contract stage left for you: `git grep -n -i "contract placeholder" -- crates/chat crates/notification services/api/src/adapters.rs`.
   Every placeholder returns the value its spec item names under "Placeholder" or "Contract
   placeholder"; you replace it with the behaviour under "Behaviour". The grep is not exhaustive:
   BG-CHAT-03, BG-CHAT-04, BG-CHAT-16 (the default `context` method lives in moderation),
   BG-CHAT-13's notification arm and BG-SOC-05's handler (both fall into `handle_event`'s
   `_ => Ok(())` arm today) have no placeholder; start those from the spec.

## 1. Branches

Three part branches, in this order:

1. `feat/backend-gaps--notification-read`: a small first notification PR with only
   `mark_conversation_read` (BG-CHAT-14's notification side, item 1 below). Chat's BG-CHAT-14 HTTP
   test needs it, so it goes first.
2. `feat/backend-gaps--chat`: the chat items.
3. `feat/backend-gaps--notification`: the other notification items, including the `room_owner`
   handler with its migration (BG-CHAT-13's notification side).

A part that needs another part's real code (yours or another owner's) stays a draft PR until that
part is merged into `feat/backend-gaps`; then merge `feat/backend-gaps` into it and mark it ready.

Create each part branch from the current `feat/backend-gaps`:
`git switch -c <part-branch> origin/feat/backend-gaps`. If `feat/backend-gaps` moves while you work
(another owner's PR lands), merge it into your part branch with `git merge origin/feat/backend-gaps`;
never rebase a pushed branch and never force-push.

## 2. Items, in the order of work

**Notification, first PR (`feat/backend-gaps--notification-read`)**

1. [BG-CHAT-14](../chat.md#bg-chat-14-reading-a-conversation-marks-its-message-notices-read) (`docs/backend-gaps/chat.md#bg-chat-14-reading-a-conversation-marks-its-message-notices-read`): the notification side: `mark_conversation_read` for real, with its three tests in `crates/notification/tests/notifications.rs` (`fix(notification)`). Open this PR first; chat's BG-CHAT-14 HTTP test waits for it.

**Chat (`feat/backend-gaps--chat`)**

2. [BG-CHAT-01](../chat.md#bg-chat-01-profile-photos-on-chatuser) (`docs/backend-gaps/chat.md#bg-chat-01-profile-photos-on-chatuser`): no migration; every view depends on `people`; `ProfileChatPhotos` in `adapters.rs` already forwards.
3. [BG-CHAT-03](../chat.md#bg-chat-03-trailing-white-space-is-trimmed-from-messages) (`docs/backend-gaps/chat.md#bg-chat-03-trailing-white-space-is-trimmed-from-messages`): `fix(chat)`.
4. [BG-CHAT-04](../chat.md#bg-chat-04-member-join-date) (`docs/backend-gaps/chat.md#bg-chat-04-member-join-date`): already real in the contract stage; add only its test (green by placeholder, see §5.1), no `feat` commit.
5. [BG-CHAT-05](../chat.md#bg-chat-05-the-next-owner-and-the-order-the-server-uses) (`docs/backend-gaps/chat.md#bg-chat-05-the-next-owner-and-the-order-the-server-uses`).
6. [BG-CHAT-06](../chat.md#bg-chat-06-the-other-person-of-a-private-conversation-in-roomdetails-screenings-row) (`docs/backend-gaps/chat.md#bg-chat-06-the-other-person-of-a-private-conversation-in-roomdetails-screenings-row`): the block check is its own `fix(chat)` commit.
7. [BG-CHAT-07](../chat.md#bg-chat-07-removed-users-date-and-removed-by) (`docs/backend-gaps/chat.md#bg-chat-07-removed-users-date-and-removed-by`): creates migration `20261216130600_chat_add_backend_gaps.sql` with its own part; BG-CHAT-12 and BG-CHAT-11 add their parts to the same file in their items (it is not on `feat/backend-gaps` yet, so it may still change).
8. [BG-CHAT-08](../chat.md#bg-chat-08-earlier-invite-codes-revoked-and-expired) (`docs/backend-gaps/chat.md#bg-chat-08-earlier-invite-codes-revoked-and-expired`).
9. [BG-CHAT-09](../chat.md#bg-chat-09-public-room-preview-for-a-non-member) (`docs/backend-gaps/chat.md#bg-chat-09-public-room-preview-for-a-non-member`).
10. [BG-CHAT-12](../chat.md#bg-chat-12-muting-a-rooms-counters) (`docs/backend-gaps/chat.md#bg-chat-12-muting-a-rooms-counters`): before BG-CHAT-10: the list selects `muted`; adds the `muted` part to the chat migration.
11. [BG-CHAT-10](../chat.md#bg-chat-10-last-message-and-its-time-in-the-room-list) (`docs/backend-gaps/chat.md#bg-chat-10-last-message-and-its-time-in-the-room-list`).
12. [BG-CHAT-11](../chat.md#bg-chat-11-replies-quoting-a-message) (`docs/backend-gaps/chat.md#bg-chat-11-replies-quoting-a-message`): adds the `reply_to` part to the chat migration.
13. [BG-CHAT-13](../chat.md#bg-chat-13-a-notice-to-the-new-owner-when-an-owner-leaves) (`docs/backend-gaps/chat.md#bg-chat-13-a-notice-to-the-new-owner-when-an-owner-leaves`): chat publishes `RoomOwnerChanged`; the notice and migration 8 are on the `--notification` branch.
14. [BG-CHAT-14](../chat.md#bg-chat-14-reading-a-conversation-marks-its-message-notices-read) (`docs/backend-gaps/chat.md#bg-chat-14-reading-a-conversation-marks-its-message-notices-read`): `fix(chat)`; its HTTP test needs item 1 (`--notification-read`). The chat PR stays a draft until that PR is merged into `feat/backend-gaps`; then merge `feat/backend-gaps` in and mark it ready.
15. [BG-CHAT-16](../chat.md#bg-chat-16-moderation-context-for-a-message-chat-side) (`docs/backend-gaps/chat.md#bg-chat-16-moderation-context-for-a-message-chat-side`): `MessageSource::context`, `RoomSource::context`.

**Notification (`feat/backend-gaps--notification`)**

16. [BG-CHAT-13](../chat.md#bg-chat-13-a-notice-to-the-new-owner-when-an-owner-leaves) (`docs/backend-gaps/chat.md#bg-chat-13-a-notice-to-the-new-owner-when-an-owner-leaves`): the notification side: migration `20261216130700_notification_add_room_owner.sql` and the `room_owner` notice.
17. [BG-SOC-05](../social.md#bg-soc-05--answering-a-match-request-clears-its-notice) (`docs/backend-gaps/social.md#bg-soc-05--answering-a-match-request-clears-its-notice`): the handler, `fix(notification)`. Add `answering_a_request_drops_the_bell_count` only if `git fetch origin && git grep -n MatchRequestDeclined origin/feat/backend-gaps -- crates/recommender/src` finds the publish; otherwise say in the PR body that @Ysk18's PR adds it.
18. [BG-SOC-07](../social.md#bg-soc-07--notification-texts-that-name-their-subject-with-the-key-part-marked) (`docs/backend-gaps/social.md#bg-soc-07--notification-texts-that-name-their-subject-with-the-key-part-marked`): parts and fallback texts first, then the port, migration `20261216130800_notification_add_subjects.sql` and the snapshot, then the `NoticeSubjectsAdapter` body in `adapters.rs`.
19. [BG-SOC-08](../social.md#bg-soc-08--posters-on-film-notifications) (`docs/backend-gaps/social.md#bg-soc-08--posters-on-film-notifications`): the poster column; `WatchlistReleaseWatchers` already fills `poster_path`.
20. [BG-SOC-09](../social.md#bg-soc-09--account-type-on-the-notification-actor) (`docs/backend-gaps/social.md#bg-soc-09--account-type-on-the-notification-actor`): last, and only after verification's BG-SOC-01 is on `feat/backend-gaps`. Until then `account_types` answers an empty map, so the swap would turn every tick off: never commit it before.

Already done for you in the contract stage: BG-CHAT-02, BG-CHAT-15 and BG-CHAT-17 (with tests), so
skip them; BG-CHAT-04's logic is real too (only its test is yours). **Who waits for you:** chat's
BG-CHAT-14 test waits for `mark_conversation_read` (item 1); moderation's BG-STAFF-05/06 HTTP tests
wait for BG-CHAT-16. **You wait for:** profile's BG-PROF-19 (`photo_versions` for the BG-CHAT-01 HTTP
tests; `review_film`, `list_title` for the BG-SOC-07 adapter test), verification's BG-SOC-01 for
BG-SOC-09, recommender's BG-SOC-05 publish (whichever PR lands second adds
`answering_a_request_drops_the_bell_count`, item 17). This is the largest share: if it slips, the
chat items without dependants (BG-CHAT-08, -09, -12) can go last.

## 3. What is already in place (do not redo it)

The contract stage (`feat(<crate>): contract for the backend gaps` commits) added, for every item:
every new DTO field with its `ToSchema` and docs, every new route with its `#[utoipa::path]` and
`ApiDoc` entry, every new service method signature, trait, port and adapter shell, the wiring in
`services/api/src/state.rs` and `main.rs`, the kernel events `MatchRequestDeclined` and
`RoomOwnerChanged`, the Cargo dependency changes, the regenerated contract and clients, and the
security rows as `planned`. Each new method returns its placeholder. Done for real already, with
tests: BG-CHAT-02, BG-CHAT-15 (`ChatService::rooms_of`), BG-CHAT-17 (`chat::RoomNames`) and
BG-SCR-08 (`screenings::ScreeningSubjects`). The contract stage wrote no migration: every
migration of this round is yours or another owner's, with the fixed names in the README's
"Migrations" table.
For you in particular: `ChatUser.photo_version`, the `ChatPhotos` port, `with_photos`,
`with_notifications` (chat depends on notification now), the `RoomDetails`/`MyRoomView`/`MemberView`
fields, `RemovalView`, `NewMessage.reply_to` and `MessageView.reply_to`, the routes
`/rooms/{room}/earlier-invites`, `/rooms/{room}/preview`, `PUT`/`DELETE /rooms/{room}/mute`,
`MemberLeftFrame.owner`; in notification `NotificationKind::RoomOwner` (23 kinds; its DB constraint
comes with your migration 8), `NotificationTextPart`/`parts`, `NoticeSubjects`/`Subject`/`SubjectOf`,
`with_subjects`, `mark_conversation_read` (`Ok(())`), `NotificationUser.account_type`,
`ReleasedFilm.poster_path`. `MemberView.joined_at` and the removal time already read the real
columns.

## 4. What you must NOT change

- **The contract shapes:** DTO field names, types and nullability, routes, status codes, query
  parameters, service method signatures, traits and port types. If you believe one must change,
  stop, do not work around it, and report to me what and why: the other owners build on the same
  shapes in parallel. "Contract" means the `pub` items: crate-internal functions (`pub(crate)`,
  `pub(super)`, private) change as the spec says, for example `people(viewer, users)`,
  `leave_locked`'s return type, `announce_left`'s parameter and `MessageView::new`.
- **Shared files:** `services/api/src/state.rs`, `services/api/src/main.rs`, the kernel,
  `contracts/`, `packages/api-types/`, `apps/mobile/lib/api/generated/` (they change only through
  `yarn api:generate`, which must give no diff). In `services/api/src/adapters.rs` change only the
  bodies the README's "Shared files" table gives you (`ProfileChatPhotos`, `NoticeSubjectsAdapter`, `WatchlistReleaseWatchers`).
- **Other owners' crates** and their `CLAUDE.md`s. If you need something from another crate that
  the contract does not give, stop and report.
- **Migrations:** only your files from the README's table, with exactly those names; never edit a
  migration already on `develop` or `feat/backend-gaps`.
- No frontend work (`apps/web`, `apps/mobile`, `tests/acceptance`): the rebuilt frontend wires the
  new fields later. Exceptions:
  - text an item says goes into `design/copy.md` in the same PR;
  - the chat PR updates `design/open-questions.md` lines 62-63 (#155: "Earlier codes", "Since
    {date}", "Removed by" and the mute counters are back) and draws them in the W-CHAT-04,
    W-CHAT-05, M-CHAT-05, M-CHAT-07, M-CHAT-08 and M-CHAT-10 frames of the `design/` pages
    (ADR 0029);
  - BG-SOC-07's new texts make old wording wrong in `db/seed/README.md` and in comments of
    `tests/acceptance` page classes (for example `NotificationDropdown.java`): update those
    comments in the same PR (comments only, no locator or step change).

## 5. How to work each item

1. **Test first.** Write the item's tests from its "Tests" part (exact file and test names) and run
   them: they must fail against the placeholder. Commit them alone as
   `test(<crate>): <what> (<item>, <finding ids>, <frames>)`, and keep the red output for the PR.
   Only behaviour tests must be red: a test the placeholder already satisfies (for example a
   hiding test whose placeholder answers `NotFound` or `null`, or BG-CHAT-04, whose logic is real)
   goes into the same `test(...)` commit and is listed in the PR body as "green by placeholder".
   Every rule that hides data (block, privacy, suspension, staff only) gets the named hiding test.
2. **Then the code**, as small as the spec allows, in `domain.rs` (pure rules) / `store.rs` (SQL on
   your own schema only, bound parameters) / `service.rs` (use cases, access checks through
   `AccessPolicy`, hidden things are `NotFound`) / `http.rs`. Commit as
   `feat(<crate>): <what> (<item>, <finding ids>, <frames>)`. Use `fix(<crate>)` only for a real
   defect: in this round only BG-CAT-10, BG-PROF-07, BG-SOC-05, BG-SOC-06, BG-CHAT-02, BG-CHAT-03,
   BG-CHAT-14 and the block check of BG-CHAT-06 (its own commit); BG-CAT-11 is `docs(screenings)`.
   Conventional Commits, lower-case subject, the crate as scope (commitlint checks it).
3. **Security rows.** For each row your item names in the README's "Security register": fill its
   Test column with the test names and set its status from `planned (backend gaps, …)` to `done`
   (the register's word for "in force") in the same PR; update the existing rows the item names
   too. A finding you do not fix goes in as an ignored test naming the rule or a `planned` row.
   Rows owned by someone else: SEC-MOD-08 (@itu-itis23-ciftcia22) gets chat's
   `MessageSource::context` in its Where column and the `crates/chat/tests/sources.rs` tests in its
   Test column, but its status is left to its owner; SEC-PROF-13 (@cigdemahmet27) is profile's;
   SEC-REC-03 (BG-SOC-05) belongs to @Ysk18. Yours to close: SEC-CHAT-10 to -13 (chat PR),
   SEC-NOTIF-04 and the SEC-NOTIF-01 update (notification PRs).
4. **Docs.** Update your crate's `CLAUDE.md` with what the spec's "Docs in the same PR" (chat.md)
   and "Order of work" (social.md) name, `design/copy.md` where an item says so, and for BG-SOC-07
   the design doc `docs/superpowers/specs/2026-11-28-notification-backend-design.md` (B3). Each
   branch carries its own docs: the `--chat` PR updates `crates/chat/CLAUDE.md`, the chat rows of
   `docs/security.md` and the `design/` pages above; the `--notification-read` and
   `--notification` PRs update `crates/notification/CLAUDE.md`, the notification rows, the
   notification texts of `design/copy.md` (`room_owner` included) and the design doc. BG-CHAT-07
   makes the example in `db/CLAUDE.md` (lines 41-44: chat's `removed_by` without a snapshot) wrong:
   update it in the chat PR and name @akifdundar for review. Add a `docs/dev-log/` entry if you
   hit a pitfall.

## 6. Checks before every PR (run them all; report failures as they are)

```
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
scripts/check-schema-boundaries.sh
yarn api:generate && git status --short      # must print nothing
yarn lint
yarn typecheck
yarn workspace @solaris/web test
(cd apps/mobile && flutter analyze && flutter test)   # the generated Dart client is shared
(cd tests/acceptance && ./mvnw test -pl projects/solaris -am -Dcucumber.execution.dry-run=true)
```

Do not claim a check passed without running it.

## 7. Pull requests

For each part branch, when its items are done and the checks pass:

```
git push -u origin <part-branch>
gh pr create --base feat/backend-gaps --head <part-branch> --title "<type>(<crate>): <summary>" --body-file <file>
```

- Title in Conventional Commits, for example `feat(chat): photos, replies, muting and room details` and `feat(notification): notice subjects, posters and read marks`.
- Body: the items with their finding ids (UI-nnn) and frame ids; the migration file; the tests
  added (and the red run of the `test(...)` commits); the security rows turned `done` or updated;
  the `CLAUDE.md` files changed; any contract question you stopped on. Name the owners of anything
  outside your crates for review.
- Open it as a draft (`--draft`) while a test still waits for another part's PR, yours or another
  owner's (section 2; the chat PR waits for `--notification-read`); mark it ready when that PR is
  merged into `feat/backend-gaps` and you merged `feat/backend-gaps` in.
- The PR **waits for review** (CODEOWNERS). Do not merge it yourself; it is merged with a merge
  commit, never squash or rebase.

End by telling me: the PRs and their state, the items done, what waits for whom, the check results,
and any question about the contract.
