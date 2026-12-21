# 0037. Staff role changes need the Admin's password; verifying an e-mail needs the account's password

- **Status:** Accepted
- **Date:** 2026-12-21
- **Deciders:** @eemreyazc (identity owner)
- **Amends:** [0013](0013-authentication-and-sessions.md) (D4 verification, D8 Google auto-link
  reasoning) and [0027](0027-link-google-without-password.md) (its residual risk for staff); the
  identity auth spec, sections 6, 8.1 and 29
- **Findings:** SR-08 (#261) and SR-04 (#257) of the 2026-12 security review; `docs/security.md`
  SEC-ID-01, SEC-ID-18, SEC-ID-21, SEC-31, SEC-65, SEC-66

## Context

**Staff roles (SR-08).** Account deletion asks for the password, or a fresh Google ID token for an
account without one, so that a stolen access token deletes nothing (SEC-ID-03). The most powerful
write, `PUT /api/admin/users/{id}/role`, asked for nothing but the Admin's bearer token and told
nobody. A few minutes with an Admin's token (or the refresh cookie) were enough to make the
attacker's own account a permanent Admin; the victim changing the password, logging out
everywhere or disconnecting Google does not take a role back.

## Decision

1. **Every role change is confirmed in the same request**, in every direction (to or from
   Moderator or Admin, and back to User). `PUT /api/admin/users/{id}/role` takes
   `{role, password}` or, for an Admin without a password (made with Google),
   `{role, google_id_token}`: a Google ID token of the Admin's own linked Google account, issued
   at most 10 minutes ago. This is the confirmation of account deletion, with its answer: a
   missing or wrong confirmation is `422 validation` ("wrong password", or deletion's Google
   message) and nothing is written. The check runs before the role, the target and the same-role
   case are looked at, so a stolen token learns nothing more than before.
2. **Wrong confirmations are limited like deletion's attempts**: 5 in 15 minutes per Admin
   (`admin_role_confirmation_failures_per_admin`). Only failures count (checked before, given back
   after a correct confirmation), so an Admin's ordinary work stays under the existing 30 role
   changes an hour.
3. **Every Admin and the user are told.** After the commit the notice E-06 "A staff role changed
   on Solaris" goes to every Admin (the deciding one included, a newly made Admin once) and to the
   user, naming the user, the old and new role, the deciding Admin and the time. It carries no
   link and no token. Nothing is sent when nothing changed (same role) or the change was refused.
   As for E-05, a mail failure is logged and does not undo the change (ADR 0014, NFR-37).
4. **Linking Google to a staff account is not changed here.** The review suggested that a staff
   account must give its password to link Google (ADR 0027's residual for staff). It needs a
   password field in the Connect flow of both clients (web W-ACCOUNT-01 and the app's account
   screen) and their design frames, and it touches the Google service that another fix of the
   same review is changing; it is left for a follow-up. The residual stays as SEC-ID-21 records
   it; point 1 already removes its worst outcome, a new Admin made with the linked Google login
   needs that Google account's fresh token or the password, and every change mails every Admin.

## Consequences

- A stolen Admin access token can no longer create or remove staff. The attacker needs the
  Admin's password (or a fresh sign-in to their Google account), and every change reaches every
  Admin's inbox.
- The admin dialog W-ADMIN-04 asks for the password, or Google sign-in for an Admin without one
  (frames D1, D7, D8 in `design/web/admin.dc.html`; texts in `design/copy.md`). The acceptance
  scenario types the seeded Admin's password.
- Mail volume: at most 30 changes an hour per Admin, times the number of Admins plus one.

## Alternatives considered

- **Confirm only changes to or from Admin.** Moderators can suspend users and hide content; a
  silent Moderator is also worth stealing, and one rule is simpler to test and to explain.
- **A second Admin approves each change.** Safer, but a course project may have one Admin, and
  the request would need a pending state, a queue and a screen.
- **An in-app notification instead of mail.** The attacker holding the session would see and
  could dismiss it; mail reaches every Admin outside the session.
