# Identity authz-policy Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Make `identity::AccessPolicy` real (blocks, privacy levels, the film-twins opt-out,
staff only in tools), add `IdentityService::suspend`, wire `RelationshipLookup`, and turn on the
teammates' tests that waited for it (T-02, WBS-2.1, risk R-03).

**Architecture:** Two new tables in schema `identity` (`blocks`, `privacy_settings`). The policy
reads them with one query per call and asks `RelationshipLookup` (late-bound, fails closed) only
for `matches_only` owners. The pure rule (effective level, who sees what) lives in `domain.rs`;
`policy.rs` loads facts and applies it. `suspend` is a service use case that locks the target's
user row first.

**Tech Stack:** Rust, axum, sqlx (PostgreSQL 17), utoipa; `#[sqlx::test]`.

**Spec:** `docs/superpowers/specs/2026-11-07-identity-auth-design.md` §5, §11.2 (binding
contract), §19–22; the suspend rules in Emre's edited review on #124; requirements FR-02.3–02.7,
FR-02.10, FR-02.12, FR-04.4, FR-15.7, UC-02.1–02.3. This plan's choices are added to the spec as
§24.

## Global Constraints

- Keep every §11.2 signature: `ensure_can_view(viewer: Option<&Actor>, owner, Scope)`,
  `visible_owners(viewer, &[UserId], Scope) -> HashSet<UserId>`, `is_blocked(a, b)`,
  `ensure_not_blocked(a, b)`, `blocked_with(user) -> HashSet<UserId>`, `is_suspended(user)`,
  `suspended_now()`, `twin_opt_outs()`. New methods may be added; none may change.
- Hidden = `AppError::NotFound`, never `Forbidden`; the blocked user is never told.
- Rules, in order: (1) owner sees own; (2) staff **in tools only**
  (`ensure_can_view_in_tools`) see everything of an existing user; (3) suspended owner hidden;
  (4) block either way hidden; (5) effective level = stricter of section and `Profile`:
  `public` everyone incl. guests, `matches_only` owner + mutual match, `private` owner only.
  Staff browsing normally follow 3–5 like anyone (decision 6).
- Defaults: every level `public`, `use_ratings_for_twins = true`; a user without a row has the
  defaults.
- `RelationshipLookup` unbound → `matches_only` behaves like `private` (fail closed).
- Migrations: new files only, `<UTC ts>_identity_<what>.sql`; user FKs `ON DELETE CASCADE` and
  indexed.
- Test-first in history: `test(identity): …` alone, red noted, then `feat`/`fix`.
- Every part: `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`,
  `cargo test --workspace --all-features --no-fail-fast`, `scripts/check-schema-boundaries.sh`,
  `yarn lint`, `yarn typecheck`, `yarn format:check`; `yarn api:generate` when routes/DTOs change.

## Review Focus

1. A user who blocked someone and is also blocked by them (two rows): one unblock must leave the
   other direction in force → `blocks.rs::unblocking_removes_only_my_direction`.
2. `visible_owners` with duplicate and unknown ids in `owners` → unknown left out, duplicates
   harmless → `policy_table.rs::visible_owners_matches_ensure_can_view` uses a duplicate and a
   ghost id.
3. Privacy PATCH with an empty body, or one field → only that field changes, `200` with all
   fields → `privacy.rs::a_partial_update_changes_only_the_given_fields`.
4. Suspension end in the past or exactly now → `422`; exactly 30 days for a Moderator → ok
   → `suspend.rs::a_moderator_suspends_for_at_most_thirty_days`.
5. The match lookup errors (database down) → error propagates, nothing becomes visible
   → `policy_table.rs::a_failing_match_lookup_hides_nothing_more`.

---

### Task 1: Blocks (`--blocks`)

**Files:**

- Create: `db/migrations/<ts>_identity_create_blocks.sql`, `crates/identity/src/store/blocks.rs`,
  `crates/identity/src/service/blocks.rs`, `crates/identity/src/http/blocks.rs`,
  `crates/identity/tests/blocks.rs`
- Modify: `crates/identity/src/policy.rs` (`is_blocked`, `blocked_with`), `store/mod.rs`,
  `service/mod.rs` (limit field), `http/mod.rs` (`ApiDoc`, router), `testing.rs` (`block`),
  `crates/identity/tests/policy.rs` (drop "nobody is blocked" half), `tests/schema.rs`,
  `services/api/tests/users_http.rs`

**Interfaces:**

- Produces: table `identity.blocks (blocker, blocked, created_at)`, PK `(blocker, blocked)`,
  `CHECK (blocker <> blocked)`, index `blocks_by_blocked (blocked)`, both FKs CASCADE.
- `IdentityService::block(&self, actor: &Actor, target: UserId) -> Result<(), AppError>`;
  `unblock(&self, actor: &Actor, target: UserId) -> Result<(), AppError>`;
  `blocked_users(&self, actor: &Actor, page: u32) -> Result<BlockedPage, AppError>` with
  `pub struct BlockedPage { items: Vec<BlockedUser>, page: u32, has_more: bool }`,
  `pub struct BlockedUser { id: UserId, username: String, blocked_at: OffsetDateTime }`
  (`ToSchema`, page size `BLOCKED_PAGE_SIZE = 50`, newest first, pages 1–1000).
- Routes: `GET /api/users/me/blocks?page=` → `200 BlockedPage`;
  `PUT /api/users/me/blocks/{user_id}` → `204`; `DELETE /api/users/me/blocks/{user_id}` → `204`.
- `identity::testing::block(db: &PgPool, blocker: UserId, blocked: UserId)`.

Rules: limit `KeyedLimit::new("block_per_user", Quota::per_hour(30))` on `block` only, checked
first; self → `Validation`; target unknown or unverified → `NotFound` (changed in the review of
#145: a user who blocked the actor, a private or a suspended one is blocked with `Ok`, spec §24); already blocked → `Ok` without a second event; new row → `UserBlocked { blocker,
blocked }` after commit; FK violation (target deleted meanwhile) → `NotFound`. Unblock removes
only `(actor, target)`; unknown target → `Ok`. The list shows every blocked user (also suspended
ones, so they can be unblocked).

- [ ] Step 1: tests in `tests/blocks.rs`: `blocking_hides_both_ways` (`is_blocked(a,b)` and
      `(b,a)` true, `ensure_not_blocked` `NotFound` both ways, `blocked_with` of each is the other),
      `blocking_yourself_is_invalid`, `blocking_an_unknown_or_hidden_user_is_not_found` (ghost id,
      unverified, suspended, someone who blocked me), `blocking_twice_keeps_one_block_and_one_event`,
      `unblocking_removes_only_my_direction`, `unblocking_restores_visibility`,
      `the_blocked_list_is_paged_newest_first`, `the_block_route_is_rate_limited` (31st → `RateLimited`),
      `the_blocked_user_is_not_told` (no event or mail to them other than `UserBlocked`);
      schema test: `blocks` cascades and `blocked` is indexed; HTTP test in `users_http.rs`:
      `block_routes_answer_204_404_422`.
- [ ] Step 2: run, note red (compile errors: missing `block`, `testing::block`).
- [ ] Step 3: commit `test(identity): block and unblock users`.
- [ ] Step 4: migration, store, service, routes, `is_blocked`/`blocked_with` real.
- [ ] Step 5: run the identity and api tests → green; full checks; `yarn api:generate`.
- [ ] Step 6: commit `feat(identity): block and unblock users`; merge `--no-ff` with the red
      result in the body; push; delete the part branch.

### Task 2: Privacy settings (`--privacy`)

**Files:**

- Create: `db/migrations/<ts>_identity_create_privacy_settings.sql`,
  `crates/identity/src/store/privacy.rs`, `crates/identity/src/service/privacy.rs`,
  `crates/identity/src/http/privacy.rs`, `crates/identity/tests/privacy.rs`
- Modify: `policy.rs` (`PrivacyLevel` gains `Serialize, Deserialize, ToSchema, PartialOrd, Ord`,
  `#[serde(rename_all = "snake_case")]`; `twin_opt_outs` real), `domain.rs`
  (`effective_level`), `testing.rs` (`set_privacy`, `opt_out_of_twins`), `http/mod.rs`

**Interfaces:**

- Table `identity.privacy_settings (user_id PK → users CASCADE, profile, diary, reviews, lists,
watchlist, stats identity.privacy_level NOT NULL DEFAULT 'public', use_ratings_for_twins
boolean NOT NULL DEFAULT true, updated_at timestamptz NOT NULL DEFAULT now())`; type
  `identity.privacy_level AS ENUM ('public','matches_only','private')`; partial index on
  `user_id WHERE NOT use_ratings_for_twins`.
- `pub struct PrivacySettings { profile, diary, reviews, lists, watchlist, stats: PrivacyLevel,
use_ratings_for_twins: bool }` (`ToSchema`, `Serialize`), `PrivacySettings::level(Scope)`.
- `pub struct PrivacyChange { all fields Option }` (`Deserialize`, `ToSchema`, `Default`).
- `IdentityService::privacy(&self, actor: &Actor) -> Result<PrivacySettings, AppError>`;
  `change_privacy(&self, actor: &Actor, change: PrivacyChange) -> Result<PrivacySettings, AppError>` (upsert, rate limit
  `KeyedLimit::new("privacy_change_per_user", Quota::per_hour(60))`).
- Routes: `GET /api/users/me/privacy` → `200 PrivacySettings`; `PATCH /api/users/me/privacy`
  (`PrivacyChange`) → `200 PrivacySettings`; `422` for an unknown level.
- `domain::effective_level(section: PrivacyLevel, profile: PrivacyLevel) -> PrivacyLevel` (the
  stricter).
- `testing::set_privacy(db, user, scope: Scope, level: PrivacyLevel)`,
  `testing::opt_out_of_twins(db, user)`.

- [ ] Step 1: tests: unit `effective_level_is_the_stricter` (all 9 pairs);
      `a_new_account_is_public_everywhere_and_shares_ratings`,
      `a_partial_update_changes_only_the_given_fields`, `an_empty_change_changes_nothing`,
      `twin_opt_outs_lists_only_users_who_turned_it_off` (and back on → gone),
      HTTP `privacy_routes_read_and_change_settings` (incl. `422` for `"friends"`).
- [ ] Step 2: red; Step 3: commit `test(identity): privacy settings and the film-twins opt-out`.
- [ ] Step 4: implement; Step 5: green + checks + `yarn api:generate`;
      Step 6: commit `feat(identity): privacy settings and the film-twins opt-out`, merge, push.

### Task 3: Policy rules and the table test (`--policy-rules`)

**Files:**

- Modify: `policy.rs`, `domain.rs` (`Relation`, `may_see`), `service/mod.rs` (lookup slot),
  `relationships.rs` (`matched_among` default method), `store/` (one facts query),
  `testing.rs` (`Matches` fake lookup)
- Create: `crates/identity/tests/policy_table.rs`
- Modify (other areas, decision 6): profile's `ReviewSource`/`ListSource`/`AboutSource`
  `snapshot` call `ensure_can_view_in_tools`; profile tests that let a moderator _browse_ a
  suspended user's content now expect `NotFound`.

**Interfaces:**

- `AccessPolicy::ensure_can_view_in_tools(&self, viewer: &Actor, owner: UserId, scope: Scope)
-> Result<(), AppError>`: staff → `Ok` for any existing owner; others → `ensure_can_view`.
- `IdentityService::bind_relationships(&self, lookup: Arc<dyn RelationshipLookup>)`: fills a
  shared `OnceLock` (second call ignored, logged); every clone and policy sees it.
- `RelationshipLookup::matched_among(&self, user: UserId, others: &[UserId]) ->
Result<HashSet<UserId>, AppError>` with a default looping `are_matched`.
- `identity::testing::Matches` (`Clone`, `Default`; `add(a, b)`), implements the trait.
- `domain::may_see(viewer_is_owner, owner_suspended, blocked, level, matched) -> bool`.

Algorithm for `visible_owners`: one query returns, for existing `owners`, `(id, suspended,
section level, profile level, blocked_with_viewer)` (defaults via `LEFT JOIN`); owner rows →
apply rules; ask `matched_among(viewer, ids needing a match)` once; guests never match.

- [ ] Step 1: `policy_table.rs`: `the_policy_table` — owners for every (profile level × section
      level × suspended) = 18; viewers owner, guest, user, match, blocked-by-owner, blocker,
      moderator browsing, admin browsing; checks `ensure_can_view` for every scope against an
      oracle in the test, and `ensure_can_view_in_tools` for user, moderator, admin, moderator who
      blocked the owner; `visible_owners_matches_ensure_can_view` (batch = singles, with a duplicate
      and a ghost); `matches_only_fails_closed_without_a_lookup`;
      `a_failing_match_lookup_hides_nothing_more`; `an_unknown_owner_is_not_found_even_in_tools`.
      Update `tests/policy.rs` (staff browsing no longer sees suspended content).
- [ ] Step 2: red; Step 3: commit `test(identity): the access policy table`.
- [ ] Step 4: profile test changes first, as `test(profile): …` (red shown), then implement the
      policy, the profile source change, and commit `feat(identity): …` / `fix(profile): …`.
- [ ] Step 5: green + checks; merge, push.

### Task 4: Suspensions (`--suspensions`)

**Files:**

- Create: `crates/identity/src/service/suspend.rs`, `crates/identity/tests/suspend.rs`
- Modify: `store/suspensions.rs` (`insert`), `store/users.rs` (lock returning role and
  username), `service/mod.rs`, `domain.rs` (`check_suspension`), `testing.rs` (doc of `suspend`)

**Interfaces:**

- `IdentityService::suspend(&self, by: &Actor, user: UserId, reason: &str, ends_at:
Option<OffsetDateTime>) -> Result<(), AppError>`.
- `domain::MODERATOR_MAX_SUSPENSION = Duration::days(30)`.

Order: `by.require(Moderator)` (`Forbidden`); reason trimmed 1–1000 chars (`Validation`);
`ends_at` ≤ now → `Validation`; `None` by a Moderator → `Forbidden`; > now + 30 days by a
Moderator → `Forbidden`; `user == by.id` → `Forbidden`; transaction: lock target `FOR UPDATE`
(missing → `NotFound`, role ≠ user → `Forbidden`), active suspension → `Conflict` (kept),
insert with `suspended_by`, `suspended_by_name` (by's username), `starts_at = now`; commit;
publish `UserSuspended { user }`.

- [ ] Step 1: tests: `a_moderator_suspends_for_at_most_thirty_days` (30 d ok; 30 d + 1 s,
      `None` → `Forbidden`), `only_an_admin_suspends_indefinitely`, `a_user_cannot_suspend`,
      `staff_cannot_be_suspended`, `nobody_suspends_themselves`,
      `an_unknown_user_is_not_found`, `a_suspended_user_cannot_be_suspended_again`,
      `the_reason_is_one_to_a_thousand_characters`, `the_end_must_be_in_the_future`,
      `a_concurrent_promotion_wins_over_a_suspension` (promotion holds the row lock, suspend waits,
      promotion commits → `Forbidden`, no row), `the_next_request_answers_account_suspended`
      (resolve and refresh → `AccountSuspended`; event published; name snapshot stored),
      `a_suspension_ends_by_itself` (clock past `ends_at` → resolves again).
- [ ] Step 2: red (missing method); for the race test, also red with `FOR UPDATE` removed.
- [ ] Step 3–6 as above: `test(identity): suspend users`, `feat(identity): suspend users`.

### Task 5: Wire and enable (`--wire-and-enable`)

**Files:**

- Modify: `services/api/src/state.rs` (bind recommender's lookup),
  `crates/recommender/src/service/matches.rs` (`MatchLookup`: holds only the pool, so identity
  holding it is no reference cycle once recommender holds identity, #94),
  `crates/recommender/src/lib.rs`, `services/api/tests/` (wiring test),
  teammates' ignored tests.

- [ ] Step 1: tests: `services/api/tests/privacy_wiring.rs::matches_only_follows_recommender_matches`
      (through `AppState`), `state_drop` still green; turn on profile's `film_reviews.rs` (4) and
      `stats.rs` (2), screenings' `events.rs` and `nights.rs` block tests (write bodies; block with
      `identity::testing::block`) as `test(profile)` / `test(screenings)` commits; note red.
- [ ] Step 2: wire; green.
- [ ] Step 3: chat (`identity_pending.rs`: 3 block tests) and recommender (`identity_pending.rs`:
      risks 15–20, 23) stay ignored with a precise reason: those services hold no `IdentityService`
      on `develop` (#100/#135 and #94 add it); list under "Found in other areas".

### Task 6: Docs (`--docs`)

- Spec §11.2 final rules, §5 tables, new §24 (choices); `crates/identity/CLAUDE.md` (public API,
  testing helpers, staff-in-tools rule); `crates/moderation/CLAUDE.md` and
  `crates/profile/CLAUDE.md` staff lines; `services/api/CLAUDE.md` (lookup wiring);
  `docs/security.md` SEC-03, SEC-ID-08, SEC-PROF-02/09/10, SEC-SCR-03 → done (or partial with
  reason), new `SEC-ID-15` (suspension rules), `SEC-ID-16` (block oracle / staff only in tools);
  dev log entry (Docker port forwarding).

### Task 7: Review fixes (`--review-fixes`)

- Fresh whole-branch review (requesting-code-review); fix test-first; security pass.
