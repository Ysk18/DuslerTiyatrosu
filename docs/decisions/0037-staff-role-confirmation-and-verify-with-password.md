# 0037. Staff role changes need the Admin's password; verifying an e-mail needs the account's password

- **Status:** Accepted, amended by [0038](0038-undo-an-unwanted-google-link.md) (wrong
  confirmations count per session, with a ceiling per user, not per Admin: SR-01)
- **Amended:** 2026-12-23 (SR-03, #256): 10 role changes an hour per Admin instead of 30, in
  Decision 2 and Consequences (`docs/security.md` SEC-ID-18, SEC-ID-33)
- **Date:** 2026-12-21
- **Deciders:** @eemreyazc (identity owner)
- **Amends:** [0013](0013-authentication-and-sessions.md) (D4 verification, D8 Google auto-link
  reasoning) and [0027](0027-link-google-without-password.md) (its residual risk for staff); the
  identity auth spec, sections 6, 8.1, 9.2 and 29
- **Findings:** SR-08 (#261) and SR-04 (#257) of the 2026-12 security review; `docs/security.md`
  SEC-ID-01, SEC-ID-18, SEC-ID-21, SEC-31, SEC-65, SEC-66

## Context

**Staff roles (SR-08).** Account deletion asks for the password, or a fresh Google ID token for an
account without one, so that a stolen access token deletes nothing (SEC-ID-03). The most powerful
write, `PUT /api/admin/users/{id}/role`, asked for nothing but the Admin's bearer token and told
nobody. A few minutes with an Admin's token (or the refresh cookie) were enough to make the
attacker's own account a permanent Admin; the victim changing the password, logging out
everywhere or disconnecting Google does not take a role back.

**Verification (SR-04).** ADR 0013 (D4) treats a verified address as proof that the mailbox owner
owns the account, and D8 auto-links a Google sign-in with that address to it. But verifying took
only the link's token, and the web page posted it as soon as it opened. Whoever registered set the
password; whoever (or whatever: a mail gateway that opens links) opened the link made the account
verified. Registering an address again replaces its pending account, so the newest, expected mail
in a victim's inbox can be the attacker's. After verification the attacker's password stayed
valid, and a Google auto-link merged the owner into that account without removing it.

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
   changes an hour (10 since 2026-12-23).
3. **Every Admin and the user are told.** After the commit the notice E-06 "A staff role changed
   on Solaris" goes to every Admin (the deciding one included, a newly made Admin once) and to the
   user, naming the user, the old and new role, the deciding Admin and the time. It carries no
   link and no token. Nothing is sent when nothing changed (same role) or the change was refused.
   As for E-05, a mail failure is logged and does not undo the change (ADR 0014, NFR-37).
4. **Verifying needs the link and the account's password.** `POST /api/auth/verify-email` takes
   `{token, password}`. The password is checked like a login and spends login's failure
   budgets (ADR 0035: 5 wrong in 15 minutes per e-mail and address, 50 an hour per e-mail, and the
   per-IP limit); a wrong one
   is `401` and the link stays usable, an invalid link is `422` as before. Opening the link does
   nothing: `POST /api/auth/verify-email/check {token}` answers only the username and the
   account's creation time (shares the 30-a-minute per-IP budget of the reset check), and the page
   W-AUTH-07 shows them and asks for the password before a button verifies. A verified account
   is therefore one whose password was given by someone holding the mailbox.
5. **Google auto-link stays as it is.** D8 links a Google sign-in to the verified account with
   the same address, when Google vouches for the address. With point 4, the password on such an
   account was proven by the mailbox holder at verification, and the Google account proves the
   same mailbox, so both credentials belong to the same person; the pre-registration takeover of
   SR-04 (paths A, B and C) needs an attacker-set password to survive verification, which point 4
   stops. Refusing auto-link with `409` (the issue's alternative) would only add a step for every
   owner. A password reset also verifies (SEC-65) and replaces the password, which proves the
   mailbox as well. Residual: accounts verified before this change keep their state (the seed and
   staging demo accounts, whose passwords the team set, and anyone who registered on staging
   before); an owner who doubts such an account resets its password, which ends every session.
6. **The app has no verification screen.** The link in E-01 opens the web page (the app has no
   deep links), so only W-AUTH-07 changes.
7. **Linking Google to a staff account is not changed here.** The review suggested that a staff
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
- Mail volume: at most 30 (10 since 2026-12-23) changes an hour per Admin, times the number of
  Admins plus one.
- **A starting point for incident alerts** (added 2026-12-23, SR-03, #256). The notice E-06, the
  role history and the hourly limit already say who changed which role and when, and slow down a
  run of changes. We see them as a first step: once the project has a proper incident system, the
  same signals (for example several Admins demoted in a short time, or the limit reached) can open
  an incident alert there instead of only sending an e-mail. Nothing of that is built today.
- Verifying costs the user one more step (typing the password they chose minutes ago); a user
  who forgot it uses "Forgot password?", whose reset also verifies the address.
- A mail scanner or a stranger who opens the link verifies nothing and learns only the username
  and the creation time, which the mailbox holder may see anyway.

## Alternatives considered

- **Confirm only changes to or from Admin.** Moderators can suspend users and hide content; a
  silent Moderator is also worth stealing, and one rule is simpler to test and to explain.
- **A second Admin approves each change.** Safer, but a course project may have one Admin, and
  the request would need a pending state, a queue and a screen.
- **An in-app notification instead of mail.** The attacker holding the session would see and
  could dismiss it; mail reaches every Admin outside the session.
- **A button on the verify page without a password** (the issue's minimum). Stops scanners, but
  not the owner who verifies the attacker's account by clicking the newest mail.
- **Auto-link removes the password and every session of the account.** Needed only while a
  verified account's password can come from someone else; after point 4 it would log the owner
  out of every device on their first Google sign-in.
