# Prompt for @itu-itis23-ciftcia22: backend gaps, screenings and moderation

Paste everything below the line into Claude Code in the dev container, in your clone of the
repository. It is self-contained: the agent needs nothing else from you except the review.

---

You are implementing my part of the "backend gaps" round of Solaris (BLG 411E): I own `screenings` and `moderation`, and this round adds what the rebuilt Movie Night, Film Event, Home and moderator screens need: my plans across rooms, vote details, cancel notes, queue filters and item context.
The plan, the decisions and every item's exact contract, behaviour, access rule, tests and
security row are written down in `docs/backend-gaps/`; your job is to fill in the logic behind a
contract that is already in place, not to design anything.

## 0. Before you start

1. The contract stage must be merged into `feat/backend-gaps` first. Check:
   `git fetch origin && git log --oneline origin/feat/backend-gaps | grep "contract for the backend gaps"`.
   If nothing is printed, stop and tell me.
2. Read, in this order: `docs/backend-gaps/README.md` (the plan: decisions, owners, order of
   work, migrations, shared files, security register, "Contract-stage notes"), `docs/backend-gaps/screenings.md`, BG-CAT-11 in `docs/backend-gaps/catalog.md` and the moderation items of `docs/backend-gaps/staff.md` (BG-STAFF-03 to BG-STAFF-07), the root
   `CLAUDE.md`, `docs/architecture.md`, `crates/screenings/CLAUDE.md`, `crates/moderation/CLAUDE.md`, `services/api/CLAUDE.md` and `db/CLAUDE.md`.
3. Find what the contract stage left for you: `git grep -n -i "contract placeholder" -- crates/screenings crates/moderation`.
   Every placeholder returns the value its spec item names under "Placeholder" or "Contract
   placeholder"; you replace it with the behaviour under "Behaviour".

## 1. Branches

- `feat/backend-gaps--screenings`: the screenings items and BG-CAT-11.
- `feat/backend-gaps--moderation`: the moderation items.

Create each part branch from the current `feat/backend-gaps`:
`git switch -c <part-branch> origin/feat/backend-gaps`. If `feat/backend-gaps` moves while you work
(another owner's PR lands), merge it into your part branch with `git merge origin/feat/backend-gaps`;
never rebase a pushed branch and never force-push.

## 2. Items, in the order of work

**Screenings (`feat/backend-gaps--screenings`)**

1. [BG-SCR-03](../screenings.md#bg-scr-03-per-participant-finished-voting-marks) (`docs/backend-gaps/screenings.md#bg-scr-03-per-participant-finished-voting-marks`): after migration `20261216130900_screenings_add_backend_gaps.sql` and the row types (spec step 1).
2. [BG-SCR-04](../screenings.md#bg-scr-04-the-winners-yes-count-and-how-it-won) (`docs/backend-gaps/screenings.md#bg-scr-04-the-winners-yes-count-and-how-it-won`).
3. [BG-SCR-05](../screenings.md#bg-scr-05-the-previous-start-of-a-changed-night-or-event) (`docs/backend-gaps/screenings.md#bg-scr-05-the-previous-start-of-a-changed-night-or-event`).
4. [BG-SCR-06](../screenings.md#bg-scr-06-who-cancelled-and-an-optional-note) (`docs/backend-gaps/screenings.md#bg-scr-06-who-cancelled-and-an-optional-note`): the cancel body (`CancelInput`) is already required and passed as `note`; the 19 test call sites already pass `None`.
5. [BG-SCR-07](../screenings.md#bg-scr-07-directors-and-platforms-on-screeningfilm) (`docs/backend-gaps/screenings.md#bg-scr-07-directors-and-platforms-on-screeningfilm`): needs catalog's BG-CAT-08 and BG-CAT-13; directors are already mapped.
6. [BG-SCR-01](../screenings.md#bg-scr-01-my-movie-nights-across-my-rooms) (`docs/backend-gaps/screenings.md#bg-scr-01-my-movie-nights-across-my-rooms`): `/api/movie-nights/mine` is routed; chat's `rooms_of` is real.
7. [BG-SCR-02](../screenings.md#bg-scr-02-my-film-events-across-my-rooms) (`docs/backend-gaps/screenings.md#bg-scr-02-my-film-events-across-my-rooms`): `/api/film-events/mine` is routed.
8. [BG-CAT-11](../catalog.md#bg-cat-11--movienightends_at-guarantee-screenings-documentation) (`docs/backend-gaps/catalog.md#bg-cat-11--movienightends_at-guarantee-screenings-documentation`): `docs(screenings)`.

**Moderation (`feat/backend-gaps--moderation`)**

9. [BG-STAFF-03](../staff.md#bg-staff-03--queue-total-and-source--reason-filters) (`docs/backend-gaps/staff.md#bg-staff-03--queue-total-and-source--reason-filters`): first, independent; `source`, `report_reason`, `filter_reason` are already parsed.
10. [BG-STAFF-04](../staff.md#bg-staff-04--author-card-on-the-queue-item) (`docs/backend-gaps/staff.md#bg-staff-04--author-card-on-the-queue-item`): needs identity's `staff_user_cards` and profile's `ProfileCardLookup` for HTTP tests.
11. [BG-STAFF-07](../staff.md#bg-staff-07--the-user-on-a-users-decision-history) (`docs/backend-gaps/staff.md#bg-staff-07--the-user-on-a-users-decision-history`).
12. [BG-STAFF-05](../staff.md#bg-staff-05--content-context-in-the-item-panel) (`docs/backend-gaps/staff.md#bg-staff-05--content-context-in-the-item-panel`): the mapping and tests; needs chat's BG-CHAT-16 and profile's `ReviewSource::context` for HTTP tests.
13. [BG-STAFF-06](../staff.md#bg-staff-06--links-on-queue-rows-room-of-a-message-diary-entry-of-a-review) (`docs/backend-gaps/staff.md#bg-staff-06--links-on-queue-rows-room-of-a-message-diary-entry-of-a-review`): uses `futures` (already a dependency).

Already done for you in the contract stage: BG-SCR-08 (`ScreeningSubjects`, with tests), so skip
it. **You wait for:** catalog's BG-CAT-08/13 (BG-SCR-07); identity's `staff_user_cards` and profile's
`ProfileCardLookup` (BG-STAFF-04, -07); chat's BG-CHAT-16 and profile's `ReviewSource::context`
(BG-STAFF-05, -06 HTTP tests). Write crate tests with fakes first; the tests that need another
owner's real code go last.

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
For you in particular: `NightDecision`, `CancelInput`, `ScreeningPerson`, `ScreeningPlatform`, the new
`MovieNight` and `FilmEvent` fields, `my_nights`/`my_events` and their routes; in moderation the
queue filters, `QueueSource`, `QueuePage.total`, `ModeratedUser`, `ItemContext` and its parts,
`QueueItem` links, `DecisionPage.user`, `ContentSource::context` with its default and the port types,
`with_profile_cards`.

## 4. What you must NOT change

- **The contract shapes:** DTO field names, types and nullability, routes, status codes, query
  parameters, service method signatures, traits and port types. If you believe one must change,
  stop, do not work around it, and report to me what and why: the other owners build on the same
  shapes in parallel.
- **Shared files:** `services/api/src/state.rs`, `services/api/src/main.rs`, the kernel,
  `contracts/`, `packages/api-types/`, `apps/mobile/lib/api/generated/` (they change only through
  `yarn api:generate`, which must give no diff). In `services/api/src/adapters.rs` change only the
  bodies the README's "Shared files" table gives you (none for you).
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

- Title in Conventional Commits, for example `feat(screenings): my plans, vote details and cancel notes` and `feat(moderation): queue filters, author card and item context`.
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
