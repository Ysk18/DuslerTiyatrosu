# Prompt for @cigdemahmet27: backend gaps, profile

Paste everything below the line into Claude Code in the dev container, in your clone of the
repository. It is self-contained: the agent needs nothing else from you except the review.

---

You are implementing my part of the "backend gaps" round of Solaris (BLG 411E): I own `profile` (the cinema, diary, reviews, lists, watchlist), and this round adds what the rebuilt screens need from it plus the service methods other areas read.
The plan, the decisions and every item's exact contract, behaviour, access rule, tests and
security row are written down in `docs/backend-gaps/`; your job is to fill in the logic behind a
contract that is already in place, not to design anything.

## 0. Before you start

1. The contract stage must be merged into `feat/backend-gaps` first. Check:
   `git fetch origin && git log --oneline origin/feat/backend-gaps | grep "contract for the backend gaps"`.
   If nothing is printed, stop and tell me.
2. Read, in this order: `docs/backend-gaps/README.md` (the plan: decisions, owners, order of
   work, migrations, shared files, security register, "Contract-stage notes"), `docs/backend-gaps/profile.md` and the profile parts of `docs/backend-gaps/staff.md` (BG-STAFF-02 `ProfileCardLookup`, BG-STAFF-05 `ReviewSource::context`), the root
   `CLAUDE.md`, `docs/architecture.md`, `crates/profile/CLAUDE.md`, `services/api/CLAUDE.md` and `db/CLAUDE.md`.
3. Find what the contract stage left for you: `git grep -n -i "contract placeholder" -- crates/profile services/api/src/adapters.rs`.
   Every placeholder returns the value its spec item names under "Placeholder" or "Contract
   placeholder"; you replace it with the behaviour under "Behaviour".

## 1. Branches

Three part branches, in this order:

1. `feat/backend-gaps--profile-providers`: BG-PROF-19, `ProfileCardLookup` (BG-STAFF-02) and
   `ReviewSource::context` (BG-STAFF-05), the items other areas wait for. Open its PR first.
2. `feat/backend-gaps--profile`: BG-PROF-01–03 and 06–18. BG-PROF-18 needs the real
   `display_names`, so this PR stays a **draft** until `--profile-providers` is merged into
   `feat/backend-gaps`; then merge `origin/feat/backend-gaps` into it and mark it ready.
3. `feat/backend-gaps--profile-release-dates`: BG-PROF-04 and BG-PROF-05. They need catalog's
   BG-CAT-12 (`CatalogService::release_dates`), which has no test double: its PR stays a
   **draft** until BG-CAT-12 is merged into `feat/backend-gaps`; then merge
   `origin/feat/backend-gaps` into it, make the tests green and mark it ready.

Create each part branch from the current `feat/backend-gaps` (the README's rule for part
branches that need another part's code: start from `origin/feat/backend-gaps` like the others,
stay a draft, merge it in once that part landed):
`git switch -c <part-branch> origin/feat/backend-gaps`. If `feat/backend-gaps` moves while you work
(another owner's PR lands), merge it into your part branch with `git merge origin/feat/backend-gaps`;
never rebase a pushed branch and never force-push.

## 2. Items, in the order of work

**`--profile-providers` (other areas wait for them)**

1. [BG-PROF-19](../profile.md#bg-prof-19--service-methods-for-other-crates) (`docs/backend-gaps/profile.md#bg-prof-19--service-methods-for-other-crates`): `display_names`, `photo_versions`, `review_film`, `list_title`.
2. [BG-STAFF-02](../staff.md#bg-staff-02--applicants-display-name-and-photo) (`docs/backend-gaps/staff.md#bg-staff-02--applicants-display-name-and-photo`): the profile part: `ProfileCardLookup` (sharing BG-PROF-19's helper).
3. [BG-STAFF-05](../staff.md#bg-staff-05--content-context-in-the-item-panel) (`docs/backend-gaps/staff.md#bg-staff-05--content-context-in-the-item-panel`): the profile part: `ReviewSource::context`; the adapter mapping in `adapters.rs` is already written.

**`--profile`, in the profile.md order**

4. [BG-PROF-01](../profile.md#bg-prof-01--lobby-which-sections-the-visitor-may-see-and-the-counts-line) (`docs/backend-gaps/profile.md#bg-prof-01--lobby-which-sections-the-visitor-may-see-and-the-counts-line`).
5. [BG-PROF-02](../profile.md#bg-prof-02--lobby-the-account-type-of-a-verified-cinema) (`docs/backend-gaps/profile.md#bg-prof-02--lobby-the-account-type-of-a-verified-cinema`).
6. [BG-PROF-03](../profile.md#bg-prof-03--totals-on-paged-sections) (`docs/backend-gaps/profile.md#bg-prof-03--totals-on-paged-sections`).
7. [BG-PROF-06](../profile.md#bg-prof-06--a-display-name-that-may-be-empty) (`docs/backend-gaps/profile.md#bg-prof-06--a-display-name-that-may-be-empty`): migration `20261216130300_profile_about_optional_display_name.sql`; `None` is refused until then (Contract-stage notes).
8. [BG-PROF-07](../profile.md#bg-prof-07--a-distinct-refusal-for-an-unreadable-or-animated-image) (`docs/backend-gaps/profile.md#bg-prof-07--a-distinct-refusal-for-an-unreadable-or-animated-image`): `fix(profile)`; its two texts go into `design/copy.md`.
9. [BG-PROF-08](../profile.md#bg-prof-08--the-callers-state-of-one-film-viewings-last-watch-lists) (`docs/backend-gaps/profile.md#bg-prof-08--the-callers-state-of-one-film-viewings-last-watch-lists`).
10. [BG-PROF-09](../profile.md#bg-prof-09--the-callers-state-of-many-films-discovery-screens) (`docs/backend-gaps/profile.md#bg-prof-09--the-callers-state-of-many-films-discovery-screens`).
11. [BG-PROF-10](../profile.md#bg-prof-10--a-lists-owner-and-updated-date) (`docs/backend-gaps/profile.md#bg-prof-10--a-lists-owner-and-updated-date`): migration `20261216130400_profile_lists_updated_at_backfill.sql`.
12. [BG-PROF-11](../profile.md#bg-prof-11--replace-a-lists-films-in-one-call-add-remove-and-order) (`docs/backend-gaps/profile.md#bg-prof-11--replace-a-lists-films-in-one-call-add-remove-and-order`).
13. [BG-PROF-12](../profile.md#bg-prof-12--move-one-film) (`docs/backend-gaps/profile.md#bg-prof-12--move-one-film`).
14. [BG-PROF-13](../profile.md#bg-prof-13--diary-month-counts-without-the-statistics) (`docs/backend-gaps/profile.md#bg-prof-13--diary-month-counts-without-the-statistics`).
15. [BG-PROF-15](../profile.md#bg-prof-15--one-diary-entry-by-id) (`docs/backend-gaps/profile.md#bg-prof-15--one-diary-entry-by-id`).
16. [BG-PROF-16](../profile.md#bg-prof-16--highest-rated-this-year-on-the-statistics) (`docs/backend-gaps/profile.md#bg-prof-16--highest-rated-this-year-on-the-statistics`).
17. [BG-PROF-17](../profile.md#bg-prof-17--film-page-rating-distribution) (`docs/backend-gaps/profile.md#bg-prof-17--film-page-rating-distribution`).
18. [BG-PROF-18](../profile.md#bg-prof-18--a-reviews-author-id-display-name-and-tick) (`docs/backend-gaps/profile.md#bg-prof-18--a-reviews-author-id-display-name-and-tick`).
19. [BG-PROF-14](../profile.md#bg-prof-14--undo-a-deleted-diary-entry) (`docs/backend-gaps/profile.md#bg-prof-14--undo-a-deleted-diary-entry`): migration `20261216130500_profile_create_deleted_diary_entries.sql`; the hourly job already calls `purge_deleted_entries`.

**`--profile-release-dates` (draft until BG-CAT-12 lands)**

20. [BG-PROF-04](../profile.md#bg-prof-04--release-date-and-director-on-profile-film-cards) (`docs/backend-gaps/profile.md#bg-prof-04--release-date-and-director-on-profile-film-cards`): needs catalog's BG-CAT-12 (`release_dates`); the tests stay red until it is merged into `feat/backend-gaps` (draft PR, section 1).
21. [BG-PROF-05](../profile.md#bg-prof-05--watchlist-the-unreleased-filter-and-the-release-date-sort) (`docs/backend-gaps/profile.md#bg-prof-05--watchlist-the-unreleased-filter-and-the-release-date-sort`): needs BG-CAT-12 too; the new `visible_watchlist` signature is a named exception in section 4.

**Who waits for you:** recommender's BG-SOC-02 (`display_names`), chat's BG-CHAT-01
(`photo_versions`), notification's BG-SOC-07 (`review_film`, `list_title`), verification's
BG-STAFF-02 and moderation's BG-STAFF-04 (`ProfileCardLookup`), moderation's BG-STAFF-05/06
(`ReviewSource::context`). **You wait for:** catalog's BG-CAT-12 (`release_dates`) for BG-PROF-04/05
(`--profile-release-dates`), and your own `--profile-providers` for BG-PROF-18 (`--profile`).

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
For you in particular: the new routes (`GET /api/profiles/me/films`, `PUT /api/lists/{id}/films`,
`PUT /api/lists/{id}/films/{film_id}/position`, `GET /api/profiles/{username}/diary/months`,
`POST /api/diary/{id}/restore`, `GET /api/diary/{id}`) are routed and documented; `film_ids` parsing
and de-duplication, the diary-months year check and `Scope::Diary` check are already real;
`ProfileCardLookup::new(db, policy)` exists in `cards.rs` and is wired.

## 4. What you must NOT change

- **The contract shapes:** DTO field names, types and nullability, routes, status codes, query
  parameters, service method signatures, traits and port types. If you believe one must change,
  stop, do not work around it, and report to me what and why: the other owners build on the same
  shapes in parallel.
  **Named exceptions** (the spec needs them; they are not used outside profile's own code and
  tests except where listed):
  - BG-PROF-06: `ProfileService::set_about(user, display_name: Option<&str>, bio: Option<&str>)`.
    Update its three callers outside the crate as part of the change:
    `services/api/tests/adapters.rs:232` and `services/api/tests/moderation_http.rs:429` and
    `:522` (pass `Some("Ada")`).
  - BG-PROF-05: `ProfileService::visible_watchlist(viewer, username, sort: WatchlistSort,
unreleased: bool, page)`.
  - BG-PROF-18: the service struct `FilmReview` gains `display_name: Option<String>` and
    `verified: bool` (the HTTP mapping cannot call anything async).
- **Shared files:** `services/api/src/state.rs`, `services/api/src/main.rs`, the kernel,
  `contracts/`, `packages/api-types/`, `apps/mobile/lib/api/generated/` (they change only through
  `yarn api:generate`, which must give no diff). In `services/api/src/adapters.rs` change only the
  bodies the README's "Shared files" table gives you: the body of `ProfileReviewSource::context` is already a plain mapping; change it only if `ReviewFacts` needs it. In
  `services/api/tests/adapters.rs` you append tests; adding `ProfileChatPhotos` to its
  `use api::adapters::{…}` line is allowed.
- **Other owners' crates** and their `CLAUDE.md`s. If you need something from another crate that
  the contract does not give, stop and report.
- **Migrations:** only your files from the README's table, with exactly those names (they override
  the `date -u` timestamp rule of `db/CLAUDE.md`); never edit a migration already on `develop` or
  `feat/backend-gaps`.
- No frontend work (`apps/web`, `apps/mobile`, `tests/acceptance`): the rebuilt frontend wires the
  new fields later. Exception: text an item says goes into `design/copy.md` in the same PR.

## 5. How to work each item

1. **Test first.** Write the item's tests from its "Tests" part (exact file and test names) and run
   them: the behaviour tests must fail against the placeholder. Tests the placeholder already
   satisfies (hiding tests, `NotFound` answers the placeholder already gives, validation that is
   already real) go into the same `test(...)` commit and are listed in the PR body as "green by
   placeholder"; only behaviour tests must be red. Commit them alone as
   `test(<crate>): <what> (<item>, <finding ids>, <frames>)`, and keep the red output for the PR.
   Every rule that hides data (block, privacy, suspension, staff only) gets the named hiding test.
   HTTP tests without a named file go into `services/api/tests/profile_http.rs`.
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
yarn api:generate && git status --short      # on a committed tree: must print nothing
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

- Title in Conventional Commits, for example `feat(profile): backend gaps for the cinema, diary and lists`.
- Body: the items with their finding ids (UI-nnn) and frame ids; the migration file; the tests
  added (and the red run of the `test(...)` commits, plus the "green by placeholder" list); the
  security rows turned `done` or updated;
  the `CLAUDE.md` files changed; any contract question you stopped on. Name the owners of anything
  outside your crates for review.
- Open it as a draft (`--draft`) while a test still waits for another part's PR (section 1:
  `--profile` waits for `--profile-providers`, `--profile-release-dates` for BG-CAT-12); mark it
  ready when that PR has landed and you merged `origin/feat/backend-gaps` in. Until then the
  waiting tests are red in the draft; say so in the PR body.
- The PR **waits for review** (CODEOWNERS). Do not merge it yourself; it is merged with a merge
  commit, never squash or rebase.

End by telling me: the PRs and their state, the items done, what waits for whom, the check results,
and any question about the contract.
