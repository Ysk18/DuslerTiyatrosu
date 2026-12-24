# 0027. Connecting Google asks for no password; every link sends a notice e-mail

- **Status:** Accepted, amended by
  [0037](0037-staff-role-confirmation-and-verify-with-password.md) (staff role changes need the
  Admin's password, so a linked Google login alone changes no role) and by
  [0038](0038-undo-an-unwanted-google-link.md), which supersedes the way back and the rate limit
  of the Consequences: a reset removes the link, Disconnect ends every other session, and link
  attempts no longer share a budget with unlink (SR-01)
- **Date:** 2026-12-03
- **Deciders:** @eemreyazc (identity owner)
- **Amends:** [0013](0013-authentication-and-sessions.md) (how a Google account is linked)
- **Design:** identity auth spec, sections 8.3, 9.2, 13 and 27; `docs/security.md` SEC-ID-21 and
  SEC-ID-24; e-mail E-05 (`design/email/google-linked.html`)
- **Requirements:** FR-01.15 and UC-01.5 A2 of the Requirements Spec say this already in #152
  (a PR into `main`; this ADR does not edit `docs/RequirementsSpec.md`)

## Context

A logged-in user can connect a Google account to their Solaris account
(`POST /api/auth/google/link`, Account → CONNECTED ACCOUNTS). From then on that Google account
logs into the Solaris account. Google sign-in also links on its own (auto-link, spec §8.3):
when the Google address is the address of an existing verified account and Google is
authoritative for it (Gmail or the Workspace domain), the first Google sign-in connects them.

The risk is the **stolen access token**. Whoever holds one for 15 minutes could connect their own
Google account. That link survives what a user normally does when they fear a break-in: "Log out
of all devices" and a password change end sessions, but the thief can sign in with Google again.

The review of #151 closed this by asking for the account's password on Connect. The design
shows Connect as one step (Google's button), as most sites do, and the extra field is a second
way to type a password into a session that might not be yours.

## Decision

1. **Connect asks for no password.** `POST /api/auth/google/link` takes only `id_token`. A body
   with any other field (such as the old `password`) is `422`, so no client sends a password
   that nothing checks. The web shows Google's "Continue with Google" button in the row; the
   app's Connect opens Google's picker at once.
2. **Every new link sends a notice e-mail**, E-05 "Google was connected to your Solaris
   account", to the account's address:
   - after a manual link (Account settings);
   - after an auto-link at Google sign-in.
     It names the Google address and the time (Istanbul time), and says what to do if it was not
     you: disconnect Google in Account settings, then change the password there (this logs out
     every other session); if you can no longer log in, reset the password.
3. **No notice** when nothing new is linked: an account created with Google (that is not a link
   to an existing account), the same Google account linked again, a later Google sign-in through
   an existing link, or a refused link (`409`, `422`, `404`).
4. The mail is sent **after commit**, like every account mail. A mail failure never undoes the
   link; it is logged with the template and the recipient's domain only (no address, no token).

## Consequences

- **Accepted residual:** someone with a stolen access token can still link their own Google
  account. The notice makes it visible to the owner at once, and the owner can undo it:
  disconnect Google, then change the password (other sessions end), or reset it.
- The notice reaches the owner only through the account's e-mail. If the attacker also controls
  that inbox, the account is lost anyway (they could reset the password).
- One step fewer on Connect, as in the design; no password field outside the login, password
  and deletion dialogs.
- Auto-linking (Gmail and Workspace addresses only, SEC-ID-23) now also tells the owner, so a
  first Google sign-in into an existing account is never silent.
- The rule "unlink needs a password" stays: without a password the user could not log in after
  disconnecting Google.
- The link and the auto-link are rate limited as before (10 link/unlink per hour per user;
  30 Google sign-ins per minute per IP), so the notices cannot be used to flood an inbox.

## Alternatives considered

- **The password every time** (what #151's review added). It closes the stolen-token path, but
  it adds a step the design does not have, puts a password field into a Google flow, and a
  Google-only account has no password at all. Rejected by Emre.
- **The password only when the session is old** (for example, logged in more than 10 minutes
  ago). It needs a "fresh login" time on every session and a second path through both clients,
  and a token stolen within those minutes still links silently. Rejected: more to build and
  test for a partial fix.
- **No password and no notice.** The simplest, but a stolen-token link would stay unnoticed
  until the user happens to open Account settings. Rejected.
