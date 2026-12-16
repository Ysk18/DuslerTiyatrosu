# Prompt for @Ysk18: backend gaps, recommender and verified accounts

Paste everything below the line into Claude Code in the dev container, in your clone of the
repository. It is self-contained: the agent needs nothing else from you except the review.

---

You are implementing my part of the "backend gaps" round of Solaris (BLG 411E): I own `recommender` and the verified accounts part of `identity` (`identity::verification`), and this round adds what the rebuilt twin, request, match and staff screens need from them.
The plan, the decisions and every item's exact contract, behaviour, access rule, tests and
security row are written down in `docs/backend-gaps/`; your job is to fill in the logic behind a
contract that is already in place, not to design anything.

## 0. Before you start

1. The contract stage must be merged into `feat/backend-gaps` first. Check:
   `git fetch origin && git log --oneline origin/feat/backend-gaps | grep "contract for the backend gaps"`.
   If nothing is printed, stop and tell me.
2. Read, in this order: `docs/backend-gaps/README.md` (the plan: decisions, owners, order of
   work, migrations, shared files, security register, "Contract-stage notes"), `docs/backend-gaps/social.md` (BG-SOC-01 to BG-SOC-06) and the verification parts of `docs/backend-gaps/staff.md` (BG-STAFF-01, BG-STAFF-02), the root
   `CLAUDE.md`, `docs/architecture.md`, `crates/recommender/CLAUDE.md`, `crates/identity/CLAUDE.md` (the verification part), `services/api/CLAUDE.md` and `db/CLAUDE.md`.
3. Find what the contract stage left for you: `git grep -n -i "contract placeholder" -- crates/recommender crates/identity/src/verification`.
   Every placeholder returns the value its spec item names under "Placeholder" or "Contract
   placeholder"; you replace it with the behaviour under "Behaviour".

## 1. Branches

- `feat/backend-gaps--verification`: BG-SOC-01, BG-SOC-06, BG-STAFF-01, BG-STAFF-02 (verification side).
- `feat/backend-gaps--recommender`: BG-SOC-02, BG-SOC-03, BG-SOC-04, BG-SOC-05 (recommender side), BG-SOC-10.

Create each part branch from the current `feat/backend-gaps`:
`git switch -c <part-branch> origin/feat/backend-gaps`. If `feat/backend-gaps` moves while you work
(another owner's PR lands), merge it into your part branch with `git merge origin/feat/backend-gaps`;
never rebase a pushed branch and never force-push.

## 2. Items, in the order of work

**Verified accounts (`feat/backend-gaps--verification`)**

1. [BG-SOC-01](../social.md#bg-soc-01--another-users-account-type-identity-verified-accounts) (`docs/backend-gaps/social.md#bg-soc-01--another-users-account-type-identity-verified-accounts`): first: recommender and notification wait for `account_types`.
2. [BG-STAFF-01](../staff.md#bg-staff-01--pending-application-total) (`docs/backend-gaps/staff.md#bg-staff-01--pending-application-total`).
3. [BG-STAFF-02](../staff.md#bg-staff-02--applicants-display-name-and-photo) (`docs/backend-gaps/staff.md#bg-staff-02--applicants-display-name-and-photo`): the verification part: the applicant's display name and photo through `ProfileCards`.
4. [BG-SOC-06](../social.md#bg-soc-06--one-description-limit-for-verification-applications) (`docs/backend-gaps/social.md#bg-soc-06--one-description-limit-for-verification-applications`): `fix(identity)`; the doc comment already says 20–500 while `DESCRIPTION_CHARS` waits for you (Contract-stage notes).

**Recommender (`feat/backend-gaps--recommender`)**

5. [BG-SOC-02](../social.md#bg-soc-02--display-name-and-account-type-on-twin-request-and-match-cards) (`docs/backend-gaps/social.md#bg-soc-02--display-name-and-account-type-on-twin-request-and-match-cards`): needs profile's BG-PROF-19 `display_names`; `with_display_names` is wired after `with_people`.
6. [BG-SOC-03](../social.md#bg-soc-03--you-both-rated-23-films-you-agree-on-most-of-them) (`docs/backend-gaps/social.md#bg-soc-03--you-both-rated-23-films-you-agree-on-most-of-them`).
7. [BG-SOC-04](../social.md#bg-soc-04--match-percent-on-requests-and-matches) (`docs/backend-gaps/social.md#bg-soc-04--match-percent-on-requests-and-matches`).
8. [BG-SOC-05](../social.md#bg-soc-05--answering-a-match-request-clears-its-notice) (`docs/backend-gaps/social.md#bg-soc-05--answering-a-match-request-clears-its-notice`): the recommender side: publish `MatchRequestDeclined` (`fix(recommender)`); notification handles it.
9. [BG-SOC-10](../social.md#bg-soc-10--a-sent-request-leaves-sent-once-the-pair-has-matched-or-the-other-person-asked-back) (`docs/backend-gaps/social.md#bg-soc-10--a-sent-request-leaves-sent-once-the-pair-has-matched-or-the-other-person-asked-back`): `fix(recommender)`; no contract change, the query in `store::sent_requests` only.

**Who waits for you:** recommender's BG-SOC-02 and notification's BG-SOC-09 wait for BG-SOC-01;
notification's BG-SOC-05 handler pairs with your publish (whichever PR lands second adds
`answering_a_request_drops_the_bell_count`). **You wait for:** profile's BG-PROF-19 (`display_names`)
for BG-SOC-02, and profile's `ProfileCardLookup` for the HTTP test of BG-STAFF-02 (use a fake
`ProfileCards` in crate tests).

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
For you in particular: `UserCard.display_name`/`account_type`, `TwinDetail.both_rated`/`agreed`,
`match_percent` on requests and matches, `Application.display_name`/`photo_version`,
`pending_count`, `account_types` and `with_profile_cards` exist with placeholders; the kernel event
`MatchRequestDeclined` exists.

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

- Title in Conventional Commits, for example `feat(recommender): names, agreement and match percent on twin cards`.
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
