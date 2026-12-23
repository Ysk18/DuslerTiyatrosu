# Moderation decisions: dismiss, remove, suspend, history

- **Date:** 2026-12-01
- **Author:** @itu-itis23-ciftcia22 (moderation owner)
- **Plan:** T-15, WBS-15.1 (backend, second part). Covers FR-15.6, FR-15.7, FR-15.8 and the
  "report reviewed" notice of FR-12.1.
- **Builds on:** the queue (`2026-11-19-moderation-queue-design.md`), the contract
  (`2026-11-13-moderation-contract-design.md`, K5 `ContentSource::remove`), ADR 0020 (account
  deletion) and ADR 0016 (kernel).
- **Reviewers:**
  - @eemreyazc: the new identity method (section 4) and `docs/security.md`;
  - @tahacali: the two notices (section 5);
  - @cigdemahmet27: the shape of the history (section 6).

## 1. Scope

The queue stores reports and flags and shows them to staff. This part lets staff close a
queue item and keeps a record of what they decided:

- **Dismiss:** the content stays (FR-15.6).
- **Remove:** the content is hidden from everyone except staff, a Movie Night or Film Event
  that has not started is cancelled, and the author is told the reason (FR-15.6).
- **Suspend the author** (optional, with either of the two above): at most 30 days for a
  Moderator; never a Moderator or an Admin (FR-15.7).
- **Every decision is recorded:** who decided, when and why, and staff can see the history of
  a user and of a content item. The reporter only learns that their report was reviewed
  (FR-15.8).

Not in this part, each with its own PR:

- the word lists, blocked domains and flag-only mode stored in the database (FR-15.2, FR-15.9);
- the linked-content table and its 5-minute job (FR-15.4);
- the spoiler-mark items (FR-15.12, WBS-15.3, after chat's marks);
- the web screens (WBS-15.2).

## 2. Rules (D1–D9)

- **D1. One decision per item.** A decision closes the item. If another moderator closed it a
  moment earlier, the answer is `Conflict` and contains that decision (UC-15.2 E3,
  `W-MOD-01.already-closed-by-another-moderator`). A new report afterwards opens a new item,
  as today.
- **D2. Action.** `dismiss` or `remove`. Suspending is a separate, optional part of the same
  decision, because a spoiler item (FR-15.12) is dismissed or the user suspended without
  removing anything.
- **D3. Reason.** Required for `remove` and for a suspension. It is one of the report reasons
  (`spam`, `harassment`, `hate_speech`, `sexual_content`, `spoiler`, `other`), plus optional
  details for the author of at most 500 characters (`W-MOD-02`, "Choose a reason. The author
  sees it."). A dismissal has no reason.
- **D4. Remove.** `ContentSource::remove(target)` for the item's kind (already built and
  idempotent: reviews, profiles, lists, messages, rooms, nights, events). It runs before the
  decision is stored. If storing then fails, the next attempt removes again (no effect) and
  stores. A removed live Movie Night is hidden and stays live (screenings D2). Since SR-19
  (#272, 2026-12-21) a removal is reversible by an Admin: `POST /api/moderation/decisions/{id}/restore`
  calls `ContentSource::restore`, which clears the owner's removed mark (a removed profile's
  display name, bio and photo are kept in `profile.removed_about` instead of being erased; a
  cancelled night or event stays cancelled; a room opens again unless it was closed before),
  and the decision records `restored_at` and `restored_by_name`. A removal is restored once, a
  dismissal is `Conflict`, and so is an older removal while a newer removal of the same
  content is still in place (a profile removed, set again and removed again). W-MOD-05 shows
  Admins a Restore content button.
- **D5. Suspend.**
  - Moderation asks identity (section 4) with the author, the reason and the end. A Moderator
    gives 1 to 30 days.
  - An Admin acting from the queue uses the same form. A longer or indefinite suspension stays
    in the admin panel (FR-04.4).
  - Identity refuses staff targets and a missing author (deleted account: there is nobody to
    suspend, so `Validation`).
  - The suspension is asked for before the decision is stored, so a refused suspension stores
    nothing and the item stays open (UC-15.2 E2: "the removal stays"; in that flow the
    moderator removes again without the suspension).
- **D6. Records outlive accounts (ADR 0020).** `decided_by` is `ON DELETE SET NULL` with
  `decided_by_name`, and the decision keeps the item's author name. A deleted moderator's
  decisions read "<name> (deleted)".
- **D7. Who sees what.**
  - Only Moderators and Admins can decide or read decisions (`actor.require(Role::Moderator)`
    first, `403`, FR-15.10).
  - The author never learns who reported them.
  - A reporter's own list shows each report as `open` or `reviewed` with its time, never the
    decision (FR-15.8).
- **D8. Notices after commit.** The kernel's `ContentRemoved { author, kind, id, reason }`
  (already defined) goes out for a removal. A new kernel variant tells the reporters that their
  report was reviewed (section 5). Both are side effects, so they use the event bus.
- **D9. Not about oneself.** A moderator does not decide an item about their own content or
  profile (the item's author is the caller): `Forbidden`, checked before anything else, and the
  item stays open for the other staff (#124 review). An Admin is held to the same rule.
  Since SR-18 (#271) the caller does not see such an item either: the queue and its count leave
  it out, its detail (with the reporters) is `NotFound`, open or closed, and so are the history
  of their own content and their own decisions history (W-MOD-04, W-MOD-05). The reporter is
  not the judge either (SR-19): a staff member who reported the item gets `Forbidden`, and a
  staff member's report takes the target as they would see it browsing (privacy, blocks, room
  membership), not with the tools' view. Each staff member makes at most 100 decisions an hour
  (`DECISIONS_PER_HOUR`, `429`; a refused one is not counted).

## 3. Table

One migration, `<timestamp>_moderation_create_decisions.sql`:

```sql
CREATE TABLE moderation.decisions (
    id               uuid        PRIMARY KEY,
    item_id          uuid        NOT NULL UNIQUE REFERENCES moderation.queue_items (id) ON DELETE CASCADE,
    action           text        NOT NULL CHECK (action IN ('dismiss', 'remove')),
    reason           text        CHECK (reason IN ('spam', 'harassment', 'hate_speech',
                                                   'sexual_content', 'spoiler', 'other')),
    details          text        CHECK (char_length(details) BETWEEN 1 AND 500),
    suspended_until  timestamptz,           -- set when the decision suspended the author
    decided_by       uuid        REFERENCES identity.users (id) ON DELETE SET NULL,
    decided_by_name  text        NOT NULL,
    decided_at       timestamptz NOT NULL DEFAULT clock_timestamp(),
    CHECK (action = 'dismiss' OR reason IS NOT NULL),
    CHECK (suspended_until IS NULL OR reason IS NOT NULL)
);
CREATE INDEX decisions_by_decider ON moderation.decisions (decided_by) WHERE decided_by IS NOT NULL;
CREATE INDEX decisions_by_time ON moderation.decisions (decided_at);
```

- **Closing an item.** `UPDATE moderation.queue_items SET closed_at = now() WHERE id = $1 AND
closed_at IS NULL` runs in the same transaction as the insert. Zero rows means D1's
  `Conflict`. The `UNIQUE (item_id)` catches the same race.
- **A user's history** goes through the item's `author_id` (indexed since the queue). A content
  item's history goes through `(kind, target_id)`.

## 4. Identity: suspending from the queue

Identity owns `identity.suspensions` (moderation never writes it, `crates/moderation/CLAUDE.md`).
`IdentityService::suspend(by, user, reason, ends_at)` came with #145: a Moderator gives an end
at most 30 days ahead, only an Admin may go further or leave it open; staff and oneself are
`Forbidden`; an active suspension is a `Conflict`; `UserSuspended` is published after its
commit. It returns `()`, so the decision keeps only `suspended_until`, the end it asked for
(the `suspension_id` column of the first draft was dropped; #124 review, @eemreyazc).

`decide` with `suspend_days` (1–30, D3):

1. The author must still have an account (`Validation` otherwise). The end is
   `now + suspend_days`.
2. In the decision's transaction the item is locked and closed first, so of two moderators
   deciding at once only one goes on (D1, SEC-MOD-02).
3. Identity suspends, with `removal_notice(reason, details)` as the reason. Identity's
   transaction is its own. A refusal drops ours, so the item stays open and nothing was
   removed: `Forbidden` (staff, oneself) and a gone author answer `Validation`, an active
   suspension `Conflict`, each saying "Decide without a suspension."
4. Then the removal, if any (idempotent), and the decision row; then our commit.

If the removal or our commit fails after identity committed, the suspension stays without a
decision; a retry answers `Conflict` ("already suspended") and the moderator decides without
one. That is rare (a database error) and leaves identity's own record of who suspended and why.

## 5. Notices (with @tahacali)

- **Removal:** `ContentRemoved { author, kind, id, reason }` exists. Moderation builds `reason`
  as one readable sentence from the reason and the details ("Spam. Ticket spam.",
  `removal_notice`), and `notification` shows it as it is after its own text (FR-12.2, "a
  removal notice also names the reason"; agreed on #105 and #124). The kernel event stays as it
  is.
- **Report reviewed:** a new kernel variant (allowed by ADR 0016), one per item (agreed with
  @tahacali on #124):

  ```rust
  /// Staff closed a queue item; its reporters learn only that it was reviewed (FR-15.8, FR-12.1).
  ReportsReviewed { item: Uuid, reporters: Vec<UserId> },
  ```

  - Published after commit with the item's live reporters in the order they reported. A
    reporter who deleted their account is left out (their `reporter_id` is `NULL`); an item
    nobody reported (a filter flag only) publishes nothing.
  - `notification` creates one "Your report was reviewed" notice per reporter, keyed
    `report_reviewed:<item>`, so a second delivery creates nothing (FR-12.6). The text is fixed:
    no actor and no reason.
  - **The notice never links to the reported content** (D7). Opening the content would tell
    the reporter the decision through a "not found" page, and `ContentRemoved` deletes the
    notices whose target is the removed content. Its target is the queue item
    (`target_kind = "report"`, `target_id = item`), and the apps open the reporter's own list
    (`GET /api/reports/mine`), where it shows as `reviewed`.
  - The two events have different recipients and targets, so their order does not matter.
  - Moderation publishes the event (this PR); notification's `report_reviewed` kind came in
    @tahacali's follow-up after #105. The reporter's own report list has no page in the apps
    yet, so until it does, opening the notice only marks it read.

## 6. Service and routes

```rust
impl ModerationService {
    /// D1–D5. `Conflict` (with the decision) when the item is already closed.
    pub async fn decide(&self, actor: &Actor, item: Uuid, input: DecisionInput)
        -> Result<Decision, AppError>;
    /// The decisions about a user's content, newest first, 50 a page (FR-15.8).
    pub async fn user_history(&self, actor: &Actor, user: UserId, before: Option<Uuid>)
        -> Result<DecisionPage, AppError>;
    /// The items and decisions of one content item (`W-MOD-05`).
    pub async fn content_history(&self, actor: &Actor, target: ContentRef)
        -> Result<Vec<ItemHistory>, AppError>;
    /// The caller's own reports: what they reported, when, `open` or `reviewed` (FR-15.8).
    pub async fn my_reports(&self, actor: &Actor, before: Option<Uuid>)
        -> Result<MyReportPage, AppError>;
}
```

| Route                                              | Who        | Answer          | Errors                                                |
| -------------------------------------------------- | ---------- | --------------- | ----------------------------------------------------- |
| `POST /api/moderation/queue/{id}/decision`         | Moderator+ | `Decision`      | `401`, `403`, `404`, `409` (with the decision), `422` |
| `GET /api/moderation/users/{id}/decisions?before=` | Moderator+ | `DecisionPage`  | `401`, `403`, `404`                                   |
| `GET /api/moderation/content/{kind}/{id}/history`  | Moderator+ | `[ItemHistory]` | `401`, `403`, `422`                                   |
| `GET /api/reports/mine?before=`                    | logged in  | `MyReportPage`  | `401`                                                 |

- `DecisionInput { action, reason?, details?, suspend_days? }`.
- `Decision` returns the action, the reason, the details, `suspended_until`, who decided (name)
  and when.
- Staff routes check the role before reading the body, as the queue routes do.

## 7. Tests (written first)

- **`crates/moderation/tests/decisions.rs`** (real users, a fake `ContentSource` that records
  `remove`):
  - dismiss closes and keeps the content;
  - remove calls the source once, closes, and publishes `ContentRemoved` and
    `ReportsReviewed` with the live reporters;
  - a second decision is `Conflict` with the first;
  - remove without a reason, details over 500 characters and 31 days are `Validation`;
  - a moderator suspending a moderator is `Forbidden` and stores nothing;
  - a moderator deciding about their own content is `Forbidden` and the item stays open (D9);
  - a suspension appears in identity and in the decision;
  - a deleted moderator's decision keeps the name;
  - the user and content histories in order, paged;
  - a reporter sees `reviewed` but not the action;
  - a User gets `Forbidden` on every staff use case.
- **`crates/identity/tests/suspend.rs`:** the rules of section 4 (Emre's area; written with
  him).
- **`services/api/tests/moderation_http.rs`:**
  - the role matrix of the new routes (guest `401`, User `403`, Moderator and Admin);
  - `409` carries the decision;
  - `POST` without a token is `401`.

## 8. Security register

- **SEC-MOD-02 (new):** "A moderator closes an item twice or two moderators decide at once."
  Measure: one decision per item, conditional close, `Conflict`.
- **SEC-MOD-03 (new):** "A moderator over-suspends or suspends staff." Measure: identity
  enforces the 30-day cap and the "never staff" rule for every caller.
- **SEC-MOD-04 (new):** "A moderator clears reports about their own content." Measure: D9.
- **SEC-ID-04:** gains `moderation/tests/decisions.rs` (a deleted moderator's decision keeps the
  name).
- **SEC-07:** the reporter's view shows no decision and the author's notice no reporter.

## 9. Open questions

1. **@eemreyazc:** section 4. Should identity's `suspend` come in this PR (reviewed by you) or
   in your admin PR first?
2. **@tahacali:** is one `ReportsReviewed` per item fine for notification, or do you prefer one
   event per reporter?
3. **Undo of a dismissal.** The design shows an Undo toast after Dismiss (`W-MOD-01` notes).
   Proposal: the web client waits 5 seconds before it sends the dismissal, and Undo cancels the
   wait, so the server never re-opens an item.
