# Moderation word lists, blocked domains and flag-only mode (backend)

T-15, FR-15.1, FR-15.2, FR-15.3, FR-15.9; screens W-MOD-06 (word lists), W-MOD-07 (blocked
domains), W-MOD-08 (settings). Builds on the moderation contract
(`2026-11-13-moderation-contract-design.md`, section 3), which keeps the filter in memory and
reloads it when staff change it. Until now the lists existed only in memory and started empty:
nothing stored them and no route changed them.

Not in this design: scanning stored content for a newly blocked domain (FR-15.4,
`W-MOD-07.scanning-existing-content`) and the web screens. Both come after this backend.

## 1. Storage (schema `moderation`)

| Table             | Columns                                                                                                                                                                                                                               | Rules                                 |
| ----------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------- |
| `word_entries`    | `id`, `list` (`en` / `tr`), `word` (as typed, trimmed), `word_key`, `action` (`block` / `flag`), `added_by`, `added_by_name`, `created_at`                                                                                            | `UNIQUE (list, word_key)`             |
| `blocked_domains` | `domain` (normalized, primary key), `added_by`, `added_by_name`, `created_at`                                                                                                                                                         | —                                     |
| `settings`        | one row: `flag_only`, `changed_by`, `changed_by_name`, `changed_at`                                                                                                                                                                   | the migration inserts the row         |
| `list_changes`    | `id`, `changed_at`, `actor_id`, `actor_name`, `change` (`word_added` / `word_changed` / `word_removed` / `domain_blocked` / `domain_unblocked` / `flag_only_changed`), `list`, `word`, `from_action`, `action`, `domain`, `flag_only` | append-only (SR-50, added 2026-12-21) |

`added_by` and `changed_by` reference `identity.users(id)` `ON DELETE SET NULL` with a name
snapshot (ADR 0020): the screens show who added an entry.

## 2. Rules (pure, `domain.rs`)

- **W1. An entry** is a word or a phrase of at most 4 words, 1–60 characters, with letters or
  digits and no control characters. Its key is its words, lower-cased the list's way (Turkish:
  `I` → `ı`, `İ` → `i`; English: the default), joined by one space. `Casino` and `casino` have
  the same key, so the second is a `Conflict`:
  `"casino" is already on the English list (Flag). Matching ignores case, so "Casino" is the same word.`
  An entry needs at least one word of 3 or more characters that is not on the common-word
  list (Turkish and English, `domain::COMMON_WORDS`): `bir`, `ve bu` or `the` would match almost
  every text, flagging every private message into the queue or refusing everything (SR-02,
  added 2026-12-21): `This entry is too common: it would match almost every text. Use a longer word or a phrase with one.`
  The check runs on every case form the filter matches (`BIR` on the Turkish list is `bır` and
  `bir`), and an entry from before the rule is not changed, only removed (#422 review). Words
  of 1–2 characters are refused for blocking too: every list applies to every text, so a short
  Turkish insult such as `am` would also refuse English text (`I am`); a phrase that holds it
  is fine.
- **W2. Phrases match** as consecutive whole words of the text, ignoring case and the
  punctuation between them (`free tickets`, `Free-Tickets!`). Single words match as before.
- **W3. A domain** is entered without a scheme, path, port or user info: `example.com`, or
  `*.example.com` (the same entry). It is lower-cased, needs a dot, and each label has letters,
  digits or `-` (punycode allowed; a Unicode or fullwidth spelling is stored in the ASCII form
  browsers resolve, UTS-46, so `bücher.example` is `xn--bcher-kva.example`, SR-49). Anything else: `Enter a domain like example.com, without
https:// or a path.` A domain blocks its subdomains (the filter already does).
- **W4. Limits.** At most 2,000 entries per word list and 2,000 blocked domains (`Conflict` past
  that), so a list loads in one answer and the filter stays small (NFR-31).

## 3. Use cases (`service.rs`)

| Use case                         | Who                       | Does                                                     |
| -------------------------------- | ------------------------- | -------------------------------------------------------- |
| `load_filter()`                  | `services/api` at startup | reads the three tables and replaces the in-memory filter |
| `word_list(actor, list)`         | Moderator, Admin          | the whole list, newest first                             |
| `add_word(actor, NewWord)`       | Moderator, Admin          | W1, W4, then reload                                      |
| `change_word(actor, id, action)` | Moderator, Admin          | then reload; unknown id `NotFound`                       |
| `remove_word(actor, id)`         | Moderator, Admin          | then reload; unknown id is `Ok`                          |
| `blocked_domains(actor)`         | Moderator, Admin          | the list, newest first                                   |
| `block_domain(actor, domain)`    | Moderator, Admin          | W3, W4, duplicate `Conflict`, then reload                |
| `unblock_domain(actor, domain)`  | Moderator, Admin          | then reload                                              |
| `settings(actor)`                | Moderator, Admin          | flag-only mode and who changed it last                   |
| `set_flag_only(actor, on)`       | Admin only                | W-MOD-08: a Moderator sees it read-only (`Forbidden`)    |

Every change writes the row and then reloads the whole filter from the database, so new
content meets the change at once (FR-15.9). Items already in the queue stay (copy.md).

## 4. Routes (staff, web only)

`GET /api/moderation/words?list=en|tr`, `POST /api/moderation/words`,
`PATCH /api/moderation/words/{id}`, `DELETE /api/moderation/words/{id}`,
`GET /api/moderation/domains`, `POST /api/moderation/domains`,
`DELETE /api/moderation/domains/{domain}`, `GET /api/moderation/settings`,
`PUT /api/moderation/settings`. The role is checked before the body or query is read, as on the
queue routes.

## 5. Security

- SEC-MOD-05: only staff read or change the lists; only an Admin turns flag-only mode on or off.
  Tested over HTTP for a user (`403`) and, for the mode, a Moderator (`403`).
- SEC-MOD-06: the lists are bounded (W4) and every entry is validated on the server (W1, W3).
- SEC-MOD-05 (SR-50): every change that took effect is appended to `list_changes` in the change's
  transaction, so turning blocking off entry by entry leaves a trace; removing what is not there
  adds nothing.
- The words themselves are never logged (the log line names the actor and the entry id).

## 6. Tests

- `domain.rs` unit tests: keys (W1), phrase matching (W2), domain parsing (W3).
- `crates/moderation/tests/word_lists.rs` (`#[sqlx::test]`): add, duplicate, change, remove,
  the reload reaching `screen` and `check_link`, `load_filter` after a restart, the limits,
  flag-only mode and its Admin rule.
- `services/api/tests/moderation_lists_http.rs`: the routes, `401` / `403`, the error contract.
