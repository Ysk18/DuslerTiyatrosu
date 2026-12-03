# Identity country setting and account deletion steps: implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this
> plan task by task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** (A) a per-account country for "Where to watch" (#75, FR-05.10); (B) an identity port
that lets other areas run a step inside account deletion's transaction, implemented by `chat`
for room ownership (FR-01.19, FR-11.7; promised on #78).

**Architecture:** A: a column on `identity.users`, a pure validator in `domain.rs`, a
`PATCH /api/users/me/country` route modelled on the username route, and `Me.country`.
B: `identity::AccountDeletionStep` (trait in layer 1, implemented in layer 4, wired in
`services/api/src/state.rs`, like `RelationshipLookup`), run on the deletion's own
connection before `DELETE FROM identity.users`; work that must wait for the commit is handed
back as `AfterCommit` futures. `chat` implements the step by reusing `leave_room`'s core.

**Tech stack:** Rust, axum, sqlx (PostgreSQL 17), utoipa, async-trait.

**Spec:** `docs/superpowers/specs/2026-11-07-identity-auth-design.md` (§6.1, §9); issue #75;
catalog film API spec §2.3 and §4 (PR #76); ADR 0020, ADR 0023 (written in Task 2).

## Global constraints

- Branches (ADR 0012): task `feat/identity-country-and-deletion-steps`; parts `--country`,
  `--deletion-steps`, `--chat-step`, `--docs`, `--review-fixes`; `git merge --no-ff` each.
- Test-first: failing tests alone as `test(<crate>): …`, red result noted, then `feat`/`fix`.
- Never edit a migration on `develop`; new file named with `date -u +%Y%m%d%H%M%S`.
- Hidden resources answer `NotFound`; request bodies use `kernel::JsonBody`.
- Nothing is published (frames, events) before commit.
- Checks before every part merge: `cargo fmt --check`, `cargo clippy --all-targets
--all-features -- -D warnings`, `cargo test --workspace --all-features`,
  `scripts/check-schema-boundaries.sh`, `yarn lint`, `yarn typecheck`, `yarn format:check`,
  `yarn api:generate` when a route or DTO changes.

## Review focus

1. Lower-case or padded country input (`" de "`): stored and answered as `DE` (domain unit test).
2. Well-formed but unassigned codes (`XX`, `UK`, `EU`, `XK`): `422`, nothing stored (use-case test).
3. An Admin's deletion attempt with a step registered: the step never runs (deletion test).
4. A step that fails after another step wrote: both writes roll back (deletion test).
5. The other side of a 1:1 conversation: the list, history, send, mark-read and report all
   behave as if it never existed (chat test).

---

### Task 1: `--country` (issue #75)

**Files:**

- Create: `db/migrations/<ts>_identity_add_user_country.sql`
- Modify: `crates/identity/src/domain.rs` (`Country`, `parse_country`, `ISO_3166_ALPHA2`),
  `src/store/users.rs` (`country` in `COLUMNS`/`UserRow`, `set_country`),
  `src/service/settings.rs` (`change_country`), `src/service/sessions.rs` (`Me.country`),
  `src/http/users.rs` (route), `src/http/mod.rs` (`ApiDoc`), `src/rate_limit.rs`
  (`Rule::CountryChangePerUser`)
- Test: `crates/identity/tests/account_settings.rs`, `services/api/tests/users_http.rs`

**Interfaces:**

- Produces: `IdentityService::change_country(&self, actor: &Actor, country: &str) -> Result<Me, AppError>`;
  `Me.country: String` (two capital letters); `PATCH /api/users/me/country` with
  `ChangeCountryRequest { country: String }` → `200 Me`.

- [ ] Migration: `ALTER TABLE identity.users ADD COLUMN country text NOT NULL DEFAULT 'TR'`
      with `CONSTRAINT users_country_check CHECK (country ~ '^[A-Z]{2}$')`.
- [ ] Failing tests (commit alone): domain unit tests `country_is_trimmed_and_upper_cased`,
      `unassigned_country_codes_are_rejected` (`XX`, `UK`, `EU`, `XK`, `AA`),
      `malformed_country_codes_are_rejected` (``, `T`, `TUR`, `T1`, `ÇA`),
      `the_country_list_is_the_249_assigned_codes` (sorted, unique, len 249);
      use cases `a_new_account_starts_in_turkey`, `country_change_is_returned_and_kept_after_a_new_login`,
      `invalid_country_is_validation_and_changes_nothing`,
      `country_changes_are_rate_limited`; HTTP `country_route_answers_me`,
      `country_route_needs_a_login`, `country_route_answers_422_for_an_unknown_code`,
      `the_contract_lists_the_country_route_and_me_country`. Red: compile errors (no API).
- [ ] Implement; `Rule::CountryChangePerUser` = 30 per hour per user; `yarn api:generate`.

### Task 2: `--deletion-steps` (identity side, ADR 0023)

Before it: if #78 is not merged, `git merge origin/feat/chat-user-keys` into the task branch.

**Files:**

- Create: `crates/identity/src/deletion_steps.rs`, `docs/decisions/0023-account-deletion-steps.md`
- Modify: `crates/identity/src/service/mod.rs` (`Inner.deletion_steps`, `with_deletion_step`),
  `src/service/delete.rs`, `src/lib.rs`; ADR 0020 header, `docs/decisions/README.md`
- Test: `crates/identity/tests/delete_account.rs`

**Interfaces:**

- Produces:
  ```rust
  #[async_trait]
  pub trait AccountDeletionStep: Send + Sync {
      fn name(&self) -> &'static str;
      async fn before_delete(&self, conn: &mut PgConnection, user: UserId)
          -> Result<AfterCommit, AppError>;
  }
  pub struct AfterCommit; // AfterCommit::nothing(), AfterCommit::new(impl Future<Output = ()> + Send + 'static)
  impl IdentityService { pub fn with_deletion_step(self, step: Arc<dyn AccountDeletionStep>) -> Self; }
  ```
- Order inside the transaction: lock user row → Admin check → live sessions → every step, in
  registration order → `delete_unless_admin` → commit → `SessionsRevoked` → each `AfterCommit`.
- A step error: log `account deletion step failed` with the step name only, return
  `AppError::internal("account deletion step failed")` (500); the transaction rolls back.

- [ ] Failing tests (commit alone): `a_step_runs_before_the_row_goes_and_sees_the_user`,
      `a_failing_step_deletes_nothing_answers_500_and_logs_nothing_personal`,
      `a_failing_step_rolls_back_the_writes_of_earlier_steps`,
      `after_commit_work_runs_only_once_the_deletion_committed`,
      `after_commit_work_is_dropped_when_the_deletion_rolls_back`,
      `steps_do_not_run_for_an_admin`. Existing tests stay as the "no steps" case. Red: compile
      errors (no trait).
- [ ] Implement; ADR 0023 amends ADR 0020; spec §6.1 "Other areas" and §20.

### Task 3: `--chat-step` (FR-01.19, FR-11.7)

**Files:**

- Create: `crates/chat/src/service/deletion.rs` (`pub struct AccountDeletion`)
- Modify: `crates/chat/src/service/rooms.rs` (`leave_locked`, `announce_left`), `src/store/rooms.rs`
  (`open_rooms_of`), `src/service/mod.rs`, `src/lib.rs`, `services/api/src/state.rs`
- Test: `crates/chat/tests/account_deletion.rs`, `services/api/tests/account_deletion.rs`

**Interfaces:**

- Consumes: Task 2's trait.
- Produces: `chat::AccountDeletion::new(&ChatService)` (holds pool-free parts: bus and hub, never
  a `ChatService`), registered with `identity.with_deletion_step(...)`.
- Rule: for every open room of the user, in room id order, lock the room; a group room runs
  `leave_locked` (hand-over or close, the code `leave_room` uses); a direct room is closed.
  After commit: `announce_left` per group room; `chat.room_closed` frame and `RoomClosed` per
  direct room.

- [ ] Failing tests (commit alone): un-ignore the two tests; extend the conversation test to
      the list, history, mark-read and both reports; add
      `a_room_moderator_takes_over_from_a_deleted_owner`,
      `deleting_the_last_member_closes_the_room_after_commit`,
      `a_room_whose_owner_deleted_their_account_can_still_be_reported`; HTTP
      `deleting_an_owner_over_http_hands_the_room_over`. Red: compile error (no
      `chat::AccountDeletion`).
- [ ] Refactor `leave_room` onto `leave_locked` + `announce_left`; implement the step; wire it.

### Task 4: `--docs`

- [ ] `crates/identity/CLAUDE.md`, identity spec (settings, §6.1, §9, §20), `crates/chat/CLAUDE.md`,
      `docs/security.md` (SEC-ID-13 country input, SEC-ID-14 deletion atomicity), dev log.
