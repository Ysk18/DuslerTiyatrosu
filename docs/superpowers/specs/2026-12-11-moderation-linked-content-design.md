# Linked content: queue stored links to newly blocked domains (FR-15.4)

- **Plan:** T-15, WBS-15.1 (FR-15.4, Should). Contract design section 6.
- **Owner:** @itu-itis23-ciftcia22 (moderation, screenings)
- **Screens:** W-MOD-07 `.scanning-existing-content` (`design/web/moderation.dc.html`), copy in
  `design/copy.md` ("Scanning existing content for {domain}…" → "Scan finished: {n} items added
  to the queue").

New content that links to a blocked domain is refused already (`Filter::check`). FR-15.4 asks
that content stored **before** the domain was blocked is found and queued. Moderation cannot read
other areas' tables, so it keeps its own index of which content links where.

## L1. The index: `moderation.linked_content`

| Column                     | Meaning                                                                |
| -------------------------- | ---------------------------------------------------------------------- |
| `target_kind`, `target_id` | the content (`ContentRef`), primary key                                |
| `author_id`                | `identity.users`, `ON DELETE CASCADE`: the index goes with the account |
| `hosts`                    | the link hosts found in the text, lower case (`text[]`)                |
| `recorded_at`              | when `screen` last saw the text                                        |

- `screen(author, target, text)` records the row when the text is stored (allow or flag) and
  has at least one link; an edit replaces `hosts`. A text without links writes nothing, so the
  common case costs no query (NFR-31).
- Only hosts are kept, never the text: the scan reads the current text from the owner area
  (L3), so the index holds no copy of anyone's words.
- Film Events: the festival and ticket links go through `screen` with the venue and note, and
  `FilmEventSource`'s snapshot includes them, so they are indexed and found again.
- Not indexed: verification links (identity, reviewed by an Admin) and link fields of other
  areas that do not go through `screen`.

## L2. Scanning a newly blocked domain

- `blocked_domains` gains `scanned_at` (null: still to scan) and `scan_queued` (how many items
  the scan added). Blocking a domain leaves `scanned_at` null; domains blocked before this
  change are marked scanned by the migration (there was no index to scan).
- `jobs::every_five_minutes(service)` (`services/api` runs it): for at most 10 domains still to
  scan, oldest first, it reads at most 200 index rows whose host is the domain or a subdomain
  of it and that this scan has not handled yet, and handles each (L3). A domain whose matches
  are all handled gets `scanned_at`.
- `moderation.linked_scans (domain, target_kind, target_id)` records each handled row, so a
  scan that is cut short or runs twice never queues the same content twice for one domain. It
  goes with the domain (`ON DELETE CASCADE`): unblocking and blocking again scans again.

## L3. Handling one match

1. Read the content now, through its `ContentSource::snapshot`, as staff (a system actor
   with the Admin role, used only here).
2. `NotFound` (deleted, or its owner area hides it from staff too): drop the index row.
3. Otherwise check the **current** text with the current filter's link rule. Still a link to a
   blocked domain: add a flag with reason `blocked_domain` (the same `store_flag` as `screen`,
   so it joins an open item of that content) and count it in `scan_queued`. The link was
   edited away: nothing.
4. A removal decision drops the content's index row, so removed content is not queued again.

## L4. API and web

- `BlockedDomain` gains `scanning: bool` and `scan_queued: i64` (contract change,
  `yarn api:generate`).
- W-MOD-07 shows the `.scanning-existing-content` state for a domain that is still scanning,
  reloads the list every 15 seconds while one is, and then says "Scan finished: {n} items added
  to the queue" with Open queue.

## Security

- The index holds hosts and ids only, is read only by the job, and goes with the account.
- The job runs as a system staff actor only to read the content's current text and author;
  nothing it reads is shown to a user, and it only adds queue items, like `screen`.
- Bounded: 10 domains and 200 rows a run; the list itself is capped at 2,000 domains.

## Tests

- `domain.rs`: link hosts of a text (schemes, `www.`, subdomains, percent-escapes), the same
  way `check_token` reads them.
- `crates/moderation/tests/linked_content.rs`: a stored link is queued after its domain is
  blocked; a subdomain too; content without a link to it is not; deleted content drops its
  row and is not queued; an edited text without the link is not queued; the same content is
  queued once per domain even when the job runs twice; unblock then block scans again; a
  removed item's content is not queued again; `scanning` and `scan_queued`.
- Web: the scanning banner, the reload while scanning, and the finished message.
