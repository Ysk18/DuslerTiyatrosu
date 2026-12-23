# Moderation queue: reports and flags

- **Date:** 2026-11-19
- **Author:** @itu-itis23-ciftcia22 (moderation owner)
- **Plan:** T-15, WBS-15.1 (backend, first part); FR-02.8, FR-15.5, FR-15.10
- **Builds on:** the moderation contract (`2026-11-13-moderation-contract-design.md`), ADR 0020
  (account deletion), identity auth spec §11.5 (rate limits)
- **Reviewers:** @eemreyazc (the new `IdentityService::usernames`, `docs/security.md`),
  @tahacali (`ModerationService::new` takes identity, see section 6)

## 1. Scope

The contract stage checked reports and filter verdicts but stored nothing. This part stores
them and shows them to staff:

- reports and filter flags are stored, with a copy of the content (contract §5);
- reports and flags on the same target form one open queue item (FR-15.5);
- `POST /api/reports` (FR-02.8) and the staff queue routes (FR-15.5, FR-15.10).

Not in this part, each with its own PR: decisions (dismiss, remove, suspend) and the history
(FR-15.6–FR-15.8), word lists, blocked domains and flag-only mode stored in the database
(FR-15.2, FR-15.9), the linked-content table and the 5-minute job (FR-15.4), and the context
line of a queue item ("Horror Thursdays · room", #56 question 36).

## 2. Tables

One migration, `<timestamp>_moderation_create_queue.sql`.

| Table                    | Holds                                                                                                                   |
| ------------------------ | ----------------------------------------------------------------------------------------------------------------------- |
| `moderation.queue_items` | one item per target and open period: `kind`, `target_id`, the author, the newest content copy, `opened_at`, `closed_at` |
| `moderation.reports`     | one row per reporter and item: reporter, reason, comment, the content copy the reporter saw, time                       |
| `moderation.flags`       | one row per flagged text: the filter's reasons, the content copy, time                                                  |

- **One open item per target.** A partial unique index on `(kind, target_id) WHERE closed_at
IS NULL`. A report or flag joins the open item or opens one. After a decision closes the item
  (next part), a new report opens a new item.
- **Copies.** Each report and flag keeps the text as it was then; the item shows the newest one.
  An author who edits a reported text cannot erase what earlier reports saw.
- **Account deletion (ADR 0020).** Reports and queue items are records about another person:
  `reporter_id` and `author_id` are nullable, `ON DELETE SET NULL`, indexed, with
  `reporter_name` and `author_name` snapshots. Staff then read "<name> (deleted)". A reported
  user cannot erase the evidence by deleting the account (SEC-ID-04).
- **Same reporter twice** counts once: `UNIQUE (item_id, reporter_id)`, insert with
  `ON CONFLICT DO NOTHING`, answer `204` either way (contract §7).
- Checks in SQL: `kind` and `reason` against their lists, comment ≤ 500 characters, at least
  one flag reason.

## 3. Names: `IdentityService::usernames`

Moderation must store the username next to each user id, and only identity can read
`identity.users`. New public method (identity owner's review):

```rust
/// Current usernames of `ids`; ids without an account are missing from the map.
pub async fn usernames(&self, ids: &[UserId]) -> Result<HashMap<UserId, String>, AppError>;
```

One query (`WHERE id = ANY($1)`). The queue screens need the same lookup, and so will chat and
screenings when they show names. The names are taken when the report or flag is stored. A
missing author or reporter is `Internal`: both are logged-in users when this runs.

## 4. Service

- `screen`: on a flag verdict, one transaction opens or joins the item, refreshes its copy and
  inserts the flag. Allow and block stay without a database call (NFR-31).
- `report`: in this order: rate limit, comment rules, `ContentSource::snapshot` as the reporter
  (hidden → `404`, SEC-06), not one's own content, then one transaction like `screen`. A second
  report by the same user changes nothing.
- **Rate limit (SEC-MOD-01):** 20 reports per hour per reporter, `KeyedLimit`
  `moderation_report_per_user`, checked before any other work. A refused report is not
  counted. `moderation::jobs::hourly` calls `retain_recent()`; `services/api` runs it with
  identity's clean-up.
- `queue(actor, kind, after)`, `queue_item(actor, id)`: `actor.require(Role::Moderator)` first
  (Admins pass, `Role` is ordered).
- `set_filter(Filter)`: replaces the in-memory filter. The word-list routes will call it after a
  change (FR-15.9); tests use it now.

## 5. Routes

| Route                            | Who        | Answer                                         | Errors                         |
| -------------------------------- | ---------- | ---------------------------------------------- | ------------------------------ |
| `POST /api/reports`              | logged in  | `204`                                          | `401`, `404`, `422`, `429`     |
| `GET /api/moderation/queue`      | Moderator+ | `QueuePage { items, next }`, oldest item first | `401`, `403`, `422` (bad kind) |
| `GET /api/moderation/queue/{id}` | Moderator+ | `QueueItemDetail`: the item, reports, flags    | `401`, `403`, `404`            |

- **Queue page:** query `kind` (optional, a `ContentKind`) and `after` (optional, the id of the
  last item seen). 50 items per page, ordered by `(opened_at, id)`; `next` is the id to pass as
  `after`, `null` on the last page.
- **`QueueItem`:** `id`, `target` (`ContentRef`), `author_id` (`null` after deletion),
  `author_name`, `text`, `report_reasons` and `filter_reasons` (distinct, in first-seen order),
  `report_count`, `flag_count`, `opened_at`, `updated_at`.
- **`QueueItemDetail`:** the item, its reports (`reporter_id`, `reporter_name`, `reason`,
  `comment`, `text`, `created_at`, oldest first) and flags (`reasons`, `text`, `created_at`).
  Reporters appear only here, on a staff route (SEC-07, FR-02.8), and never to the staff member
  the item is about: the queue leaves out items about the caller's own content and the detail
  answers `404`, open or closed (SR-18, decisions design D9).
- Filter reasons in JSON: `blocked_word`, `flagged_word`, `insecure_link`, `blocked_domain`.
- Moderation routes are web only (FR-15.10). The app's generated client still contains them,
  because there is one contract; the app never calls them.

## 6. Wiring and other branches

`ModerationService::new(db, identity)` now takes the identity service, for the names.
`services/api/src/state.rs` already builds identity first. Branches that build
`ModerationService::new(db)` in tests (chat on #60) add `identity` after merging `develop`; the
compiler points at each line.

## 7. Tests

- `crates/identity/tests/usernames.rs`: known ids map to their names; unknown ids are missing.
- `crates/moderation/tests/queue.rs` (real users from `identity::testing`): a flag and two
  reports on one target form one item with `report_count` 2 (FR-15.5 acceptance); the same
  reporter twice counts once; an edit's copy does not replace an earlier report's; oldest first,
  the kind filter and paging; a closed item is not joined; the 21st report in an hour is
  `RateLimited`; a deleted reporter and a deleted author leave their names (ADR 0020); a User is
  refused the queue.
- `services/api/tests/moderation_http.rs`: the role matrix of the queue routes (guest `401`,
  User `403`, Moderator and Admin `200`, FR-15.10), `POST /api/reports` → `204`, and the
  reported user cannot read the queue (FR-02.8 acceptance).
- The contract tests in `crates/moderation/tests/contract.rs` now use real users.
