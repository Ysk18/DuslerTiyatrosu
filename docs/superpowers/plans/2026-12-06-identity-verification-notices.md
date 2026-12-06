# Verified accounts: revocation reason and decision notices (V10) — implementation plan

Design: `docs/superpowers/specs/2026-11-16-identity-verified-accounts-design.md` (V10 Pending,
V4, V7); notification design `docs/superpowers/specs/2026-11-28-notification-backend-design.md`
(B4: "verification decisions … added when their owners agree"). Product owner decisions of
2026-12-06: the revocation reason is **required** and shown to the user; the notices are built
now, so the texts of #180 ("They have been notified", "They are told in their notifications")
stay. The verification side is written by @Ysk18; the notification parts are written by him too
and reviewed by their owner @tahacali.

Requirements: FR-03.2 (status shown to the applicant), FR-03.3, FR-03.5, FR-04.6, FR-12.1;
WBS-3.1, WBS-3.2, WBS-3.3.

## Stage 1 — required revocation reason (identity; PR stacked on #180, then `develop`)

1. Migration `*_identity_add_verification_revocation_reason.sql`: `revocation_reason text`,
   1–500 characters, only on a revoked row. Rows revoked before the migration keep `NULL`, so
   the service (not the table) makes it required. Reviewer: @akifdundar.
2. `test(identity)` first (red), then `feat(identity)`:
   - `revoke(actor, user, reason)`: reason trimmed, 1–500 characters, else `422` and nothing
     changes (same rule as `domain::validate_reason`, but required).
   - The applicant's `GET /api/verification/me` shows the reason on a `revoked` status.
   - The admin history's `verification_revoked` entry carries the reason.
   - HTTP: `POST /api/admin/users/{id}/revoke-verification` takes `{ "reason": "…" }`;
     a missing body or reason is `422`.
3. Web: W-ADMIN-07 gets the REASON field (required; error "Add a reason. They see it on their
   status card." — new text, product owner approved); W-VERIFIED-03 shows the reason under "Your
   blue tick was removed".
4. Mobile: M-VERIFIED-04 shows the reason on the revoked status.
5. `yarn api:generate`; contract change reviewed by @eemreyazc. `docs/security.md`: the reason is
   bounded and stored only for the applicant (no new row unless a measure changes).

## Stage 2 — the decision event (kernel + identity; PR from `develop`)

1. `kernel::DomainEvent::VerificationDecided { user, application, decision, reason }` with
   `VerificationDecision { Approved, Rejected, Revoked }` (ADR 0016: a new variant needs no ADR;
   the kernel owners review it). `reason` is the rejection note or the revocation reason, the
   same text the applicant already sees on their status card.
2. `VerificationService::with_events(EventBus)`, wired in `services/api/src/state.rs`.
   `approve`, `reject` and `revoke` publish **after the commit**; a refused or lost decision
   (`403`, `404`, `409`, `422`) publishes nothing.
3. Tests (`test(identity)` first): one event per decision with the right fields; none on
   failure; a second decision on the same application publishes nothing.

## Stage 3 — the notices (notification; after #105 merges; reviewer @tahacali)

1. Migration: add `verification_approved`, `verification_rejected`, `verification_revoked` to
   the `kind` check, and a target kind for the applicant's own verification page.
2. `NotificationKind` variants and texts from `design/copy.md` (M-NOTIF-01 / W-NOTIF-02):
   "Your application was approved", "Your application was not approved", "Your blue tick was
   removed". The reason goes in `detail` (as `content_removed` does), bounded by `DETAIL_MAX`.
3. Handler for `VerificationDecided`: idempotent (`event_key =
   verification:{application}:{decision}`), no actor (the deciding Admin is not shown), no
   block or suspension check needed (the notice comes from the platform, not a user).
4. Tests: one notice per decision, the same event twice gives one notice, the reason is shown.

## Stage 4 — the rows on web and mobile (after #140 and #159 merge; reviewer @tahacali)

- Icon per kind and the link: web `/settings/verified`, mobile `Routes.verified`.
- Tests on both clients; acceptance scenario for the 12-10 regression: an Admin approves deniz's
  application and deniz finds the notice.

## Order and checks

Stage 1 and 2 do not wait for anyone; 3 waits for #105, 4 for #140/#159. Each stage is its own
task branch and PR into `develop`, with part branches and the checks of `/CLAUDE.md`. The
product owner approves each stage before the next one starts.
