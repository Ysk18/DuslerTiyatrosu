# Prompt for @akifdundar: backend gaps, identity and catalog

Paste everything below the line into Claude Code in the dev container, in your clone of the
repository. It is self-contained: the agent needs nothing else from you except the review.

**One step for you, before the agent starts (BG-ID-07).** The country list comes from TMDB, and
the agent has no TMDB token (never give it one, never paste it into a prompt). In your own
terminal, on the current `feat/backend-gaps`, run:

```
curl -s -H "Authorization: Bearer $TMDB_ACCESS_TOKEN" \
  "https://api.themoviedb.org/3/watch/providers/regions?language=en-US" \
  > crates/identity/src/countries.json
yarn prettier --write crates/identity/src/countries.json   # `yarn format:check` covers it
git add crates/identity/src/countries.json
git commit -m "chore(identity): TMDB watch-provider regions"
git push
```

---

You are implementing my part of the "backend gaps" round of Solaris (BLG 411E): I own `catalog` and, for this round, also take over the identity items from @eemreyazc (auth, account, settings, privacy) and the identity parts of two staff items.
The plan, the decisions and every item's exact contract, behaviour, access rule, tests and
security row are written down in `docs/backend-gaps/`; your job is to fill in the logic behind a
contract that is already in place, not to design anything.

## 0. Before you start

1. The contract stage must be merged into `feat/backend-gaps` first. Check:
   `git fetch origin && git log --oneline origin/feat/backend-gaps | grep "contract for the backend gaps"`.
   If nothing is printed, stop and tell me.
2. Read, in this order: `docs/backend-gaps/README.md` (the plan: decisions, owners, order of
   work, migrations, shared files, security register, "Contract-stage notes"), `docs/backend-gaps/identity.md`, `docs/backend-gaps/catalog.md` and the identity parts of `docs/backend-gaps/staff.md` (BG-STAFF-02, BG-STAFF-04), the root
   `CLAUDE.md`, `docs/architecture.md`, `crates/identity/CLAUDE.md`, `crates/catalog/CLAUDE.md`, `services/api/CLAUDE.md` and `db/CLAUDE.md`.
3. Find what the contract stage left for you:
   `git grep -n -i "contract placeholder" -- crates/identity ':!crates/identity/src/verification' crates/catalog`.
   Every placeholder returns the value its spec item names under "Placeholder" or "Contract
   placeholder"; you replace it with the behaviour under "Behaviour".
   `crates/identity/src/verification/` is @Ysk18's (BG-STAFF-01, BG-STAFF-02's verification side,
   BG-SOC-01, BG-SOC-06): do not change it.
4. Check that `crates/identity/src/countries.json` exists on `feat/backend-gaps` (TMDB's
   watch-provider regions, committed by me as `chore(identity): TMDB watch-provider regions`). If it
   is missing, stop and ask me for it. Never call TMDB from identity, and never ask for a TMDB token.

## 1. Branches

- `feat/backend-gaps--identity-providers` (first, small): BG-STAFF-04's identity part
  (`IdentityService::staff_user_cards`). It is a concrete method, so moderation cannot fake it in its
  tests: open this PR before anything else.
- `feat/backend-gaps--identity`: the identity items (BG-ID-01 … BG-ID-07). Branch it from
  `feat/backend-gaps` after `--identity-providers` has landed, or merge that in when it lands.
- `feat/backend-gaps--catalog`: the catalog items. The README allows a first small PR for the
  service methods others wait for (`feat/backend-gaps--catalog-providers` with BG-CAT-12, BG-CAT-08
  and BG-CAT-13); open it first if profile or screenings are waiting. BG-ID-07's catalog test
  (`film_page_shows_platforms_of_any_stored_country`) goes on the catalog branch, which owns
  `crates/catalog/tests/film_api.rs`.

For this round the README's flow overrides ADR 0012's "parts merge into the task branch without a
PR": each part branch is a PR into `feat/backend-gaps` (section 7). `crates/identity/` is still
@eemreyazc's in `.github/CODEOWNERS`, so the identity PRs request his review.

Create each part branch from the current `feat/backend-gaps`:
`git switch -c <part-branch> origin/feat/backend-gaps`. If `feat/backend-gaps` moves while you work
(another owner's PR lands), merge it into your part branch with `git merge origin/feat/backend-gaps`;
never rebase a pushed branch and never force-push.

## 2. Items, in the order of work

**Identity providers (`feat/backend-gaps--identity-providers`)**

0. [BG-STAFF-04](../staff.md#bg-staff-04--author-card-on-the-queue-item) (`docs/backend-gaps/staff.md#bg-staff-04--author-card-on-the-queue-item`): the identity part only: `IdentityService::staff_user_cards` for real (moderation waits for it); repeated ids count once, more than 100 distinct ids is `AppError::Internal`.

**Identity (`feat/backend-gaps--identity`)**

1. [BG-ID-05](../identity.md#bg-id-05--password_changed_at-on-me) (`docs/backend-gaps/identity.md#bg-id-05--password_changed_at-on-me`): migration `20261216130000_identity_add_password_changed_at.sql`; first, it settles `Me`.
2. [BG-STAFF-02](../staff.md#bg-staff-02--applicants-display-name-and-photo) (`docs/backend-gaps/staff.md#bg-staff-02--applicants-display-name-and-photo`): the identity part is already complete (`crates/identity/src/profile_cards.rs`, re-exported in `lib.rs`); nothing to build and no test of yours. Only check it matches staff.md; profile implements it.
3. (BG-STAFF-04's identity part is item 0, on `--identity-providers`.)
4. [BG-ID-01](../identity.md#bg-id-01--username-availability) (`docs/backend-gaps/identity.md#bg-id-01--username-availability`): together with BG-ID-02: both add `Rule`s.
5. [BG-ID-02](../identity.md#bg-id-02--password-strength-preview) (`docs/backend-gaps/identity.md#bg-id-02--password-strength-preview`).
6. [BG-ID-03](../identity.md#bg-id-03--check-a-reset-link-before-the-form) (`docs/backend-gaps/identity.md#bg-id-03--check-a-reset-link-before-the-form`).
7. [BG-ID-06](../identity.md#bg-id-06--preview-my-cinema-as-visitor--logged-in--match) (`docs/backend-gaps/identity.md#bg-id-06--preview-my-cinema-as-visitor--logged-in--match`).
8. [BG-ID-07](../identity.md#bg-id-07--every-where-to-watch-country) (`docs/backend-gaps/identity.md#bg-id-07--every-where-to-watch-country`): reads `crates/identity/src/countries.json` (section 0, step 4); its catalog test is on the catalog branch.
9. [BG-ID-04](../identity.md#bg-id-04--suspension-notice-reason-and-end) (`docs/backend-gaps/identity.md#bg-id-04--suspension-notice-reason-and-end`): the largest; three proof kinds; the handler already parses the proofs (Contract-stage notes).

**Catalog (`feat/backend-gaps--catalog`)**

10. [BG-CAT-09](../catalog.md#bg-cat-09--catalogue-in-english) (`docs/backend-gaps/catalog.md#bg-cat-09--catalogue-in-english`): first, but only its migration `20261216130100_catalog_add_text_language.sql`, `tmdb::LANGUAGE = "en-US"` and the writers' `text_language`. The relanguage job (`jobs::relanguage`, `--relanguage`, `catalog:relanguage` in root `package.json` and root `CLAUDE.md`, the runbook step) comes after BG-CAT-07 (item 18a).
11. [BG-CAT-01](../catalog.md#bg-cat-01--release-date-and-upcoming-on-the-film-page) (`docs/backend-gaps/catalog.md#bg-cat-01--release-date-and-upcoming-on-the-film-page`): together with BG-CAT-12 (one release-date rule).
12. [BG-CAT-12](../catalog.md#bg-cat-12--catalogservicerelease_dates-service-method-for-profile) (`docs/backend-gaps/catalog.md#bg-cat-12--catalogservicerelease_dates-service-method-for-profile`): profile waits for it.
13. [BG-CAT-02](../catalog.md#bg-cat-02--directors-on-film-cards) (`docs/backend-gaps/catalog.md#bg-cat-02--directors-on-film-cards`): with BG-CAT-03 and BG-CAT-04 (all in the card and search SQL).
14. [BG-CAT-03](../catalog.md#bg-cat-03--search-sort-and-total-count) (`docs/backend-gaps/catalog.md#bg-cat-03--search-sort-and-total-count`).
15. [BG-CAT-04](../catalog.md#bg-cat-04--genre-filter-any-of) (`docs/backend-gaps/catalog.md#bg-cat-04--genre-filter-any-of`).
16. [BG-CAT-05](../catalog.md#bg-cat-05--role-filter-on-apipeople) (`docs/backend-gaps/catalog.md#bg-cat-05--role-filter-on-apipeople`).
17. [BG-CAT-06](../catalog.md#bg-cat-06--known-for-department-on-the-person-page) (`docs/backend-gaps/catalog.md#bg-cat-06--known-for-department-on-the-person-page`).
18. [BG-CAT-07](../catalog.md#bg-cat-07--full-filmography-of-a-person) (`docs/backend-gaps/catalog.md#bg-cat-07--full-filmography-of-a-person`): after BG-CAT-05; migration `20261216130200_catalog_create_person_films.sql`; the role filter of BG-CAT-05 and the `director` / `actor` film filters then also read `person_films`.
    18a. BG-CAT-09's relanguage job (catalog.md, BG-CAT-09 "Relanguage job"), now that `people.filmography_fetched_at` exists.
19. [BG-CAT-08](../catalog.md#bg-cat-08--stream--rent--buy-logo-and-mubi) (`docs/backend-gaps/catalog.md#bg-cat-08--stream--rent--buy-logo-and-mubi`): then BG-CAT-13; `Platform::Mubi` exists without its TMDB provider mapping (Contract-stage notes).
20. [BG-CAT-13](../catalog.md#bg-cat-13--catalogserviceplatform_links-for-many-films-service-method-for-screenings) (`docs/backend-gaps/catalog.md#bg-cat-13--catalogserviceplatform_links-for-many-films-service-method-for-screenings`): screenings waits for it.
21. [BG-CAT-10](../catalog.md#bg-cat-10--coming-soon-turkish-dates-first-within-a-day) (`docs/backend-gaps/catalog.md#bg-cat-10--coming-soon-turkish-dates-first-within-a-day`): `fix(catalog)`.

**Who waits for you:** profile's BG-PROF-04/05 wait for BG-CAT-12; screenings' BG-SCR-07 waits
for BG-CAT-08 and BG-CAT-13; moderation's BG-STAFF-04 and BG-STAFF-07 wait for `staff_user_cards`.
Land those early (`--identity-providers`, `--catalog-providers`). **You wait for:** profile's `ProfileCardLookup` only for an end-to-end HTTP test of
the staff cards, if you write one (use a fake `ProfileCards` in the crate tests). BG-CAT-11 is not
yours (screenings).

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
For you in particular: the identity routes `GET /api/users/username-available`,
`POST /api/auth/password-strength`, `POST /api/auth/password/reset/check`,
`POST /api/auth/suspension`, the privacy preview and the country list are routed and documented;
`Me.password_changed_at`, `StaffUserCard`, `ProfileCards`/`ProfileCard` exist. In catalog the new
query parameters (`sort`, `genre_match`, `role`) are already parsed and validated, and the new DTO
fields are filled with their placeholders.

## 4. What you must NOT change

- **The contract shapes:** DTO field names, types and nullability, routes, status codes, query
  parameters, service method signatures, traits and port types. If you believe one must change,
  stop, do not work around it, and report to me what and why: the other owners build on the same
  shapes in parallel.
- **Shared files:** `services/api/src/state.rs`, `services/api/src/main.rs`, the kernel,
  `contracts/`, `packages/api-types/`, `apps/mobile/lib/api/generated/` (they change only through
  `yarn api:generate`, which must give no diff). One allowed exception: BG-CAT-09 changes the
  `PersonPageDto.biography` doc (Turkish → English), so on `--catalog` the regenerated contract,
  TypeScript types and Dart client differ in that one doc text; commit that regenerated diff with
  BG-CAT-09 and nothing else in those folders. In `services/api/src/adapters.rs` change only the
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
   A compile error counts as red (a test calling a function the spec names but the code does not
   have yet, such as `domain::check_username`, `domain::preview`, `domain::is_upcoming`). Tests of
   parts the contract stage already made real pass at once (the `sort` / `genre_match` / `role`
   parsing, the query and proof rejections, `staff_user_cards`' role check, the MUBI search URL):
   put them in the same `test(...)` commit and list them in the PR body as "green by placeholder"
   (the README's test-first rule).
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
4. **Docs.** Update your crate's `CLAUDE.md` with what the spec's "Docs in the same PR" names
   (identity.md and catalog.md each end with that list), and `design/copy.md` where an item says
   so. Add a `docs/dev-log/` entry if you hit a pitfall.

## 6. Checks before every PR (run them all; report failures as they are)

```
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
scripts/check-schema-boundaries.sh
yarn api:generate && git status --short      # must print nothing (except BG-CAT-09's biography doc, section 4)
yarn lint
yarn typecheck
yarn workspace @solaris/web test
(cd apps/mobile && flutter analyze && flutter test)   # the generated Dart client is shared
```

The acceptance dry run
(`cd tests/acceptance && ./mvnw test -pl projects/solaris -am -Dcucumber.execution.dry-run=true`)
needs a JDK, which the dev container does not have: ask me to run it on the host, and report it as
"not run here" until I do.

Do not claim a check passed without running it.

## 7. Pull requests

For each part branch, when its items are done and the checks pass:

```
git push -u origin <part-branch>
gh pr create --base feat/backend-gaps --head <part-branch> --title "<type>(<crate>): <summary>" --body-file <file>
```

- Title in Conventional Commits, for example `feat(identity): backend gaps for auth, account and privacy` and `feat(catalog): backend gaps for search, people and where to watch`.
- Body: the items with their finding ids (UI-nnn) and frame ids; the migration file; the tests
  added (and the red run of the `test(...)` commits); the security rows turned `done` or updated;
  the `CLAUDE.md` files changed; any contract question you stopped on. Name the owners of anything
  outside your crates for review.
- Open it as a draft (`--draft`) while a test still waits for another owner's PR (section 2); mark it
  ready when that PR has landed and you merged `feat/backend-gaps` in.
- The PR **waits for review** (CODEOWNERS; the identity PRs request @eemreyazc). Do not merge it
  yourself; it is merged with a merge commit, never squash or rebase.

End by telling me: the PRs and their state, the items done, what waits for whom, the check results,
and any question about the contract.
