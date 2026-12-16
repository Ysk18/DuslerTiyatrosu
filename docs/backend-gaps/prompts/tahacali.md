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
   placeholder"; you replace it with the behaviour under "Behaviour".

## 1. Branches

- `feat/backend-gaps--chat`: the chat items.
- `feat/backend-gaps--notification`: the notification items, `mark_conversation_read` (BG-CHAT-14's
  notification side) and the `room_owner` handler with its migration (BG-CHAT-13's notification side).

Create each part branch from the current `feat/backend-gaps`:
`git switch -c <part-branch> origin/feat/backend-gaps`. If `feat/backend-gaps` moves while you work
(another owner's PR lands), merge it into your part branch with `git merge origin/feat/backend-gaps`;
never rebase a pushed branch and never force-push.

## 2. Items, in the order of work

**Chat (`feat/backend-gaps--chat`)**

1. [BG-CHAT-01](../chat.md#bg-chat-01-profile-photos-on-chatuser) (`docs/backend-gaps/chat.md#bg-chat-01-profile-photos-on-chatuser`): migration `20261216130600_chat_add_backend_gaps.sql` (shared with -07, -11, -12); every view depends on `people`; `ProfileChatPhotos` in `adapters.rs` already forwards.
2. [BG-CHAT-03](../chat.md#bg-chat-03-trailing-white-space-is-trimmed-from-messages) (`docs/backend-gaps/chat.md#bg-chat-03-trailing-white-space-is-trimmed-from-messages`): `fix(chat)`.
3. [BG-CHAT-04](../chat.md#bg-chat-04-member-join-date) (`docs/backend-gaps/chat.md#bg-chat-04-member-join-date`).
4. [BG-CHAT-05](../chat.md#bg-chat-05-the-next-owner-and-the-order-the-server-uses) (`docs/backend-gaps/chat.md#bg-chat-05-the-next-owner-and-the-order-the-server-uses`).
5. [BG-CHAT-06](../chat.md#bg-chat-06-the-other-person-of-a-private-conversation-in-roomdetails-screenings-row) (`docs/backend-gaps/chat.md#bg-chat-06-the-other-person-of-a-private-conversation-in-roomdetails-screenings-row`): the block check is its own `fix(chat)` commit.
6. [BG-CHAT-07](../chat.md#bg-chat-07-removed-users-date-and-removed-by) (`docs/backend-gaps/chat.md#bg-chat-07-removed-users-date-and-removed-by`).
7. [BG-CHAT-08](../chat.md#bg-chat-08-earlier-invite-codes-revoked-and-expired) (`docs/backend-gaps/chat.md#bg-chat-08-earlier-invite-codes-revoked-and-expired`).
8. [BG-CHAT-09](../chat.md#bg-chat-09-public-room-preview-for-a-non-member) (`docs/backend-gaps/chat.md#bg-chat-09-public-room-preview-for-a-non-member`).
9. [BG-CHAT-12](../chat.md#bg-chat-12-muting-a-rooms-counters) (`docs/backend-gaps/chat.md#bg-chat-12-muting-a-rooms-counters`): before BG-CHAT-10: the list selects `muted`.
10. [BG-CHAT-10](../chat.md#bg-chat-10-last-message-and-its-time-in-the-room-list) (`docs/backend-gaps/chat.md#bg-chat-10-last-message-and-its-time-in-the-room-list`).
11. [BG-CHAT-11](../chat.md#bg-chat-11-replies-quoting-a-message) (`docs/backend-gaps/chat.md#bg-chat-11-replies-quoting-a-message`).
12. [BG-CHAT-13](../chat.md#bg-chat-13-a-notice-to-the-new-owner-when-an-owner-leaves) (`docs/backend-gaps/chat.md#bg-chat-13-a-notice-to-the-new-owner-when-an-owner-leaves`): chat publishes `RoomOwnerChanged`; the notice and migration 8 are on the notification branch.
13. [BG-CHAT-14](../chat.md#bg-chat-14-reading-a-conversation-marks-its-message-notices-read) (`docs/backend-gaps/chat.md#bg-chat-14-reading-a-conversation-marks-its-message-notices-read`): `fix(chat)`; needs notification's `mark_conversation_read` for its HTTP test.
14. [BG-CHAT-16](../chat.md#bg-chat-16-moderation-context-for-a-message-chat-side) (`docs/backend-gaps/chat.md#bg-chat-16-moderation-context-for-a-message-chat-side`): `MessageSource::context`, `RoomSource::context`.

**Notification (`feat/backend-gaps--notification`)**

15. [BG-CHAT-14](../chat.md#bg-chat-14-reading-a-conversation-marks-its-message-notices-read) (`docs/backend-gaps/chat.md#bg-chat-14-reading-a-conversation-marks-its-message-notices-read`): the notification side: `mark_conversation_read` for real (chat waits for it).
16. [BG-CHAT-13](../chat.md#bg-chat-13-a-notice-to-the-new-owner-when-an-owner-leaves) (`docs/backend-gaps/chat.md#bg-chat-13-a-notice-to-the-new-owner-when-an-owner-leaves`): the notification side: migration `20261216130700_notification_add_room_owner.sql` and the `room_owner` notice.
17. [BG-SOC-05](../social.md#bg-soc-05--answering-a-match-request-clears-its-notice) (`docs/backend-gaps/social.md#bg-soc-05--answering-a-match-request-clears-its-notice`): the handler, `fix(notification)`.
18. [BG-SOC-09](../social.md#bg-soc-09--account-type-on-the-notification-actor) (`docs/backend-gaps/social.md#bg-soc-09--account-type-on-the-notification-actor`): needs verification's BG-SOC-01.
19. [BG-SOC-07](../social.md#bg-soc-07--notification-texts-that-name-their-subject-with-the-key-part-marked) (`docs/backend-gaps/social.md#bg-soc-07--notification-texts-that-name-their-subject-with-the-key-part-marked`): parts and fallback texts first, then the port, migration `20261216130800_notification_add_subjects.sql` and the snapshot, then the `NoticeSubjectsAdapter` body in `adapters.rs`.
20. [BG-SOC-08](../social.md#bg-soc-08--posters-on-film-notifications) (`docs/backend-gaps/social.md#bg-soc-08--posters-on-film-notifications`): the poster column; `WatchlistReleaseWatchers` already fills `poster_path`.

Already done for you in the contract stage: BG-CHAT-02, BG-CHAT-15 and BG-CHAT-17 (with tests), so
skip them. **Who waits for you:** chat's BG-CHAT-14 test waits for `mark_conversation_read`;
moderation's BG-STAFF-05/06 HTTP tests wait for BG-CHAT-16. **You wait for:** profile's BG-PROF-19
(`photo_versions` for the BG-CHAT-01 HTTP test; `review_film`, `list_title` for the BG-SOC-07 adapter
test), verification's BG-SOC-01 for BG-SOC-09, recommender's BG-SOC-05 publish (whichever PR lands
second adds `answering_a_request_drops_the_bell_count`). This is the largest share: if it slips, the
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
  shapes in parallel.
- **Shared files:** `services/api/src/state.rs`, `services/api/src/main.rs`, the kernel,
  `contracts/`, `packages/api-types/`, `apps/mobile/lib/api/generated/` (they change only through
  `yarn api:generate`, which must give no diff). In `services/api/src/adapters.rs` change only the
  bodies the README's "Shared files" table gives you (`ProfileChatPhotos`, `NoticeSubjectsAdapter`, `WatchlistReleaseWatchers`).
- **Other owners' crates** and their `CLAUDE.md`s. If you need something from another crate that
  the contract does not give, stop and report.
- **Migrations:** only your files from the README's table, with exactly those names; never edit a
  migration already on `develop` or `feat/backend-gaps`.
- No frontend work (`apps/web`, `apps/mobile`, `tests/acceptance`): the rebuilt frontend wires the
  new fields later. Exception: text an item says goes into `design/copy.md` in the same PR.

## 5. How to work each item

1. **Test first.** Write the item's tests from its "Tests" part (exact file and test names) and run
   them: they must fail against the placeholder. Commit them alone as
   `test(<crate>): <what> (<item>, <finding ids>, <frames>)`, and keep the red output for the PR.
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
4. **Docs.** Update your crate's `CLAUDE.md` with what the spec's "Docs in the same PR" names, and
   `design/copy.md` where an item says so. Add a `docs/dev-log/` entry if you hit a pitfall.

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
- Open it as a draft (`--draft`) while a test still waits for another owner's PR (section 2); mark it
  ready when that PR has landed and you merged `feat/backend-gaps` in.
- The PR **waits for review** (CODEOWNERS). Do not merge it yourself; it is merged with a merge
  commit, never squash or rebase.

End by telling me: the PRs and their state, the items done, what waits for whom, the check results,
and any question about the contract.
