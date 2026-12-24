# `moderation` crate

Spam and profanity filter, link checks, the moderator review queue, content removal and suspension decisions.

- **Plan:** T-15 Content Moderation
- **Owner:** @itu-itis23-ciftcia22
- **Layer:** 2 (see the layer graph in `/CLAUDE.md`)
- **May depend on:** `kernel`, `identity` (already in `Cargo.toml`; do not add crates from the same or a higher layer)
- **Used by:** `chat`, `screenings`; `profile` through its `TextScreen` port (adapter in `services/api`)

## Layout

`domain.rs` pure rules (unit tests next to them) · `store.rs` SQL on the `moderation` schema only ·
`service.rs` use cases, the only door other crates use · `http.rs` routes + `ApiDoc`. Split a
file into a folder (`store/`, `http/`) when it grows; keep the four roles.

## Owns

- Schema `moderation`: `queue_items`, `reports`, `flags` (queue design), `decisions` (decisions
  design), `spoiler_marks` (contract K6), `word_entries`, `blocked_domains`, `settings` (word
  lists design), `list_changes` (who changed the lists or the mode, append-only, SR-50), `linked_content`, `linked_scans` (linked content design). Migrations:
  `db/migrations/*_moderation_*.sql`.
- Routes: `POST /api/reports`, `GET /api/reports/mine` (any logged-in user); `/api/moderation/*`
  (Moderator and Admin, web only): `GET /api/moderation/queue`, `GET /api/moderation/queue/{id}`,
  `POST /api/moderation/queue/{id}/decision`, `GET /api/moderation/users/{id}/decisions`,
  `GET /api/moderation/content/{kind}/{id}/history`, `/api/moderation/words` (`GET ?list=`,
  `POST`, `PATCH`/`DELETE /{id}`), `/api/moderation/domains` (`GET`, `POST`, `DELETE /{domain}`),
  `/api/moderation/settings` (`GET`; `PUT` Admin only)
- Jobs: `jobs::hourly` (forget idle rate-limit keys) and `jobs::every_five_minutes` (the
  linked content scan, FR-15.4), both run by `services/api`
- Events: publishes `ContentRemoved` (to the author) and `ReportsReviewed` (to the reporters)

## Public API

Contract: `docs/superpowers/specs/2026-11-13-moderation-contract-design.md`. Queue:
`docs/superpowers/specs/2026-11-19-moderation-queue-design.md`. Decisions:
`docs/superpowers/specs/2026-12-01-moderation-decisions-design.md`. Linked content:
`docs/superpowers/specs/2026-12-11-moderation-linked-content-design.md`.

- `ModerationService::new(db, identity)`: identity gives the usernames stored next to user ids.
  `.with_events(bus)` publishes the decisions' notices on the shared bus (`services/api`).
- `ModerationService::screen(author, target, text)`: every user text, before it is stored.
  Block → `Validation`; flag → stored and queued, with the list entries it matched as they
  are then (`moderation.flag_matches`, `QueueFlag.matches`, #467; the panel masks them).
  `screen_private` for a private
  conversation's text (chat's messages, a night's title and cancel note there): block →
  `Validation`, a flag stores nothing and the links are not indexed (SR-02); staff see it only
  through a report.
- `ModerationService::text_check()`: a `TextCheck` over the shared word lists for a text no user
  wrote (upcoming films from TMDB, SEC-CAT-06); its `allows(text)` is `false` when the filter
  blocks it, and nothing is queued. It holds only the lists, so catalog keeps it without a
  reference cycle (`services/api`'s `ModerationFilmScreen`).
- `ModerationService::check_link(url)`: URL fields (Film Event links). Also implements
  `identity::LinkCheck` for verification links (identity SEC-VER-02).
- `ModerationService::report(reporter, NewReport)`: FR-02.8. Stored with a copy of the content;
  20 per hour per reporter (SEC-MOD-01). A user hidden from the reporter is still reported when
  the two have met (`Encounters`, registered with `set_encounters` in `services/api`; the copy is
  the username only; SR-20, SEC-MOD-10).
- `ModerationService::queue(actor, QueueQuery)`, `queue_item(actor, id)`: staff only, and never
  an item about the caller's own content (left out of the queue and `total`, `NotFound` for the
  detail, the content history and the caller's own decisions history; SR-18).
  `QueueQuery` filters by `kind`, `source` (`reports`, `filter`, `spoiler_marks`),
  `report_reason` and `filter_reason`, all together; `QueuePage.total` counts every page and
  ignores `after` (BG-STAFF-03, one shared `WHERE` in `store`).
- Item panel context (BG-STAFF-05, SEC-MOD-08): for an **open** item, `queue_item` asks the
  owner's `ContentSource::context(id, domain::PANEL_AROUND)` (3 before and 3 after; the trait
  method defaults to `Ok(None)`) after letting the connection go, and maps the port types
  (`ContentContext`, `ContextRoom`, `ContextItem`, `ContextReview`, `ContextScreening`) to
  `ItemContext`, naming the authors with one `usernames` call. A private conversation's source
  gives the room and the target only (a night there: the room's kind, no time or people, #468);
  closed items and the histories carry no context; there is no route to read further.
- Author card and history header (BG-STAFF-04, BG-STAFF-07, SEC-MOD-09): `ModeratedUser` from
  `IdentityService::staff_user_cards` (role, join date, suspensions; staff only), the profile
  card through `identity::ProfileCards` bound with `with_profile_cards` (as the staff viewer may
  see it: no staff bypass, decision 7; unbound gives `null`s) and `store::removals_about` (the
  queue item itself left out). `QueueItemDetail.author` is `null` after the account is deleted;
  `user_history` answers `NotFound` without a verified account and carries `DecisionPage.user`.
  Real-wiring tests: `services/api/tests/moderation_context.rs`.
- Queue-row links (BG-STAFF-06): `queue`, `queue_item` and `content_history` fill each row's
  `author_username` (one lookup), and the `room` (message, room, night, event) or
  `diary_entry_id` (review) from `context(id, 0)`, each target once, 8 at a time with `futures`'
  `buffer_unordered`, no connection held. `Ok(None)` (gone) leaves the link `null`; a failing source fails the request.
- `ModerationService::set_filter(Filter)`: replaces the filter in memory (tests).
- `ModerationService::spoiler_marks(author, marks, reached)` and
  `spoiler_marks_closed_at(author)` (FR-15.12, contract K6): chat hands over the author's
  counted spoiler marks; `reached` opens or joins the author's `user` item, otherwise only an
  open one is updated. The item shows them (`spoiler_mark_count`, `spoiler_marks` in the
  detail), with the text chat sent, so a deleted message stays visible. Closing an item with
  marks resets chat's count.
- Word lists, blocked domains and flag-only mode (FR-15.1–FR-15.3, FR-15.9; design
  `docs/superpowers/specs/2026-12-06-moderation-word-lists-design.md`): `load_filter()` reads them
  from the database (`services/api` calls it at startup), and every change reloads it:
  `word_list`, `add_word`, `change_word`, `remove_word`, `blocked_domains`, `block_domain`,
  `unblock_domain`, `settings`, `set_flag_only` (Admin); each change that took effect is appended
  to `list_changes` in its transaction (SR-50). Entries are 1–4 words (phrases match as
  consecutive words), 2,000 per list (SEC-MOD-05, SEC-MOD-06).
- `ContentSource` (`snapshot`, `remove`, `context`, `in_private_conversation`: SR-02, the scan
  leaves such content alone; chat's messages and screenings' nights answer it): implemented by
  each area that owns content; a `ContentSnapshot` is `ContentSnapshot::by(author, text)` or,
  for content that stays after its author deleted their account,
  `of_deleted_account(name, text)` (still reported, scanned and removed; no suspension or author
  notice, SR-22),
  registered with `set_source` in `services/api/src/state.rs`. `context` is for the staff tools
  only (chat's message and room sources, profile's review source through its adapter).
- `ModerationService::restore(actor, decision)` (Admin, SR-19): undoes a removal through
  `ContentSource::restore` and records `restored_at` / `restored_by_name`; once per removal.
  Route `POST /api/moderation/decisions/{id}/restore`; W-MOD-05 shows Admins Restore content.
- `ModerationService::decide(actor, item, DecisionInput)`: dismiss or remove with a reason, one
  decision per item (`Conflict` names the first), `ContentRemoved` after a removal and
  `ReportsReviewed` to the live reporters after every decision. `suspend_days` (1–30) asks
  `IdentityService::suspend` for the author inside the decision's lock (design section 4);
  a refusal leaves the item open. An item about the caller's own content, or one the caller
  reported, is `Forbidden` (D9, SR-19); 100 decisions an hour per staff member
  (`DECISIONS_PER_HOUR`). A staff member's `report` snapshots the target as a plain user.
- `ModerationService::user_history(actor, user, before)`, `content_history(actor, target)`:
  staff only, newest first, 50 a page (FR-15.8, W-MOD-04, W-MOD-05).
- `ModerationService::my_reports(actor, before)`: the caller's reports as `open` or `reviewed`,
  never the decision (D7).
- Linked content (FR-15.4): `screen` keeps the link hosts of every stored text with a link
  (`linked_content`; a text without one costs no query). `scan_linked_content()` (the
  five-minute job) takes the blocked domains whose scan has not finished (10 a run, 200 contents
  each), reads every content that links to one again from its owner area as a system staff
  actor, and queues it with `blocked_domain` if it still links there. Gone content leaves the
  index, a removal decision drops it, and `linked_scans` handles each content once per domain.
  `BlockedDomain` carries `scanning` and `scan_queued` (`tests/linked_content.rs`,
  `services/api/tests/moderation_linked_content.rs`).
- `AccountDeletion::new()`: identity's deletion step (ADR 0023), registered in `services/api/src/state.rs`: deletes the deleting account's `linked_content` rows except those of nights and events, which keep a `NULL` author (SR-22, #424 review).
- `ModerationCounts::new(db)`: users' reports for the admin statistics; implements `identity::StatsSource`, registered in `services/api/src/state.rs` (FR-04.7, ADR 0026; `tests/counts.rs`).

## Web screens

`apps/web/src/features/moderation/` (WBS-15.2): the queue with the item panel, the remove
dialog and the suspend dialog at `/moderation` (W-MOD-01, W-MOD-02, W-MOD-03: a removal with
`suspend_days` of 1, 7 or 30), the histories at `/moderation/users/:userId` (W-MOD-04) and
`/moderation/content/:kind/:contentId` (W-MOD-05), the word lists at `/moderation/words/:list`
(W-MOD-06, `tr` first), the blocked domains at `/moderation/domains` (W-MOD-07) and flag-only
mode at `/moderation/settings` (W-MOD-08, Admins change it). Every page sits in
`ModerationLayout`: the staff navigation (shown only after `GET /api/moderation/settings`
answers, so only to staff) and the flag-only banner (C-BANNER, Admins get Turn off);
`useModerationSettings()` and `useFlagOnly()` (`settings.ts`) read and change the mode.
A `user` item lists the author's spoiler marks (FR-15.12, `W-MOD-01.spoiler-marks`): who marked
each message, in which room and when, the text veiled as a spoiler; the queue row counts them.
Offensive text and spoilers are veiled until revealed. W-MOD-07 shows the scan of stored
content for a newly blocked domain (`.scanning-existing-content`, FR-15.4): it looks again every
15 seconds while a scan runs, then says how many items it queued, with Open queue. Not built
yet: the keyboard shortcuts, the author's role badge (the queue item has no role, so a staff
author is refused by the server instead of a disabled button), and masking offensive list
entries (W-MOD-06 note: an entry has no "offensive" mark).

## Rules for this area

- Keep `Filter` pure and fast: it runs synchronously on every message and review.
- Word lists cover Turkish and English; keep a labelled test set of real-looking examples (R-04).
- If the filter misjudges too much, switch it to flag-only mode instead of blocking (R-04 contingency).
- Only HTTPS links are allowed in shared content.
- Suspension state belongs to `identity`: moderation asks `identity` to suspend, it does not store it.
- Records about other people (reports, queue items, later decisions) keep the user id as
  `ON DELETE SET NULL` with a `*_name` snapshot (ADR 0020), and a copy of the content as it was.
- Staff routes check `actor.require(Role::Moderator)` before reading the query, so a non-staff
  caller gets `403` and nothing else. Axum's `Query` and `Path` rejections are plain text: take
  `Result<Query<_>, QueryRejection>` and map it to `AppError` to keep the error contract.

## Using identity

Contract defined in `docs/superpowers/specs/2026-11-07-identity-auth-design.md` (§10–11, §20);
available once identity's auth-core is on `develop`.

- Handlers take `actor: kernel::Actor` (login required; add `security(("bearer" = []))` to the
  `#[utoipa::path]`) or `actor: Option<Actor>` (anonymous allowed). Never parse tokens.
- Reference users only by `UserId` (`REFERENCES identity.users(id)`); usernames can change.
- Tests: create users with `identity::testing::register_and_verify` (dev-dependency
  `identity = { workspace = true, features = ["test-util"] }`) or the seeded demo users.
- Moderator routes: `actor.require(Role::Moderator)?` at the top. Staff see reported content
  whatever its privacy, block or suspension only in the tools: content sources check
  `AccessPolicy::ensure_can_view_in_tools` (profile's sources do). Browsing the site, staff
  follow privacy and blocks like anyone (FR-02.4, authz-policy).
- Suspending: `IdentityService::suspend(by, user, reason, ends_at)` (Moderator: at most 30
  days ahead, an end required; Admin: any; `Conflict` when already suspended).
- Suspension is stored by `identity` (`identity.suspensions`); ask identity to suspend.
- Reports live in `moderation` (spec §16 option A, agreed on PR #23).
