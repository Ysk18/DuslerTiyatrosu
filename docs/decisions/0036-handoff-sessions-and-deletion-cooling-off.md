# 0036. Hand-off sessions end with the app session; a deleted account's e-mail and username wait 30 days

- **Status:** Accepted
- **Date:** 2026-12-21
- **Deciders:** @eemreyazc (identity owner)
- **Amends:** [0021](0021-auth-additions.md) (point 2, the web hand-off code: the web session it
  makes); the rest of 0021 stays
- **Findings:** SR-27 of the 2026-12 security review (#280); `docs/security.md` SEC-ID-05
- **Design:** identity auth spec, sections 7.2, 8.6 and 32

## Context

ADR 0021 lets the app open the web statistics page logged in: the app issues a 60-second code,
the browser redeems it and gets a new web session (identity auth spec, section 8.6). That session
is an ordinary one: 30 days sliding, 90 days absolute, with no link back to the app session that
issued the code.

The user tapped a statistics card, not a login form, and nothing lists sessions. Someone who logs
into the app on a shared phone, opens the statistics and logs out of the app leaves the phone's
browser logged in as them for weeks (SR-27).

## Decision

1. **A web session made by a hand-off code has a parent:** the app session that issued the code
   (`identity.sessions.parent_id`, a nullable reference to `identity.sessions`). A login and a
   Google sign-in have none.
2. **It lives only as long as its parent.** Every path that revokes one session (logout, refresh
   token reuse) revokes its children in the same statement and lists them in the same
   `SessionsRevoked` event; the paths that revoke all of a user's sessions (log out of all
   devices, password reset, the operator's reset) and account deletion already include them. The
   session check of every credential (`session_access`: resolver, refresh, WebSocket ticket, `/ws`
   re-check, suspension notice) also treats a child as ended once its parent is revoked, past its
   absolute end or deleted, so an app session that simply expires ends the browser's session too.
3. **A password change made in that browser detaches it.** The change ends every other session,
   the app's too; the browser proved the password, so it stays logged in as an ordinary session.

## Consequences

- Logging out of the app, the app's refresh-token reuse detection or the end of the app session
  also logs the browser out (its next request or refresh answers `401`, its sockets close).
- A stolen app access token (the residual of SEC-ID-05) still becomes a web session, but one that
  ends with the app's logout.
- One more `EXISTS` on the parent row in the per-request session check, only for sessions with a
  parent (an indexed primary-key lookup).
- The clean-up deletes an ended parent with its children (`ON DELETE CASCADE`); they ended with it.

## Alternatives considered

- **A short fixed life for hand-off sessions (for example 24 hours, no sliding):** simpler, but
  the browser still outlives an app logout for up to a day, and the statistics page would log the
  user out mid-use the next day.
- **A "list my devices" screen:** the identity spec's non-goal; more UI, and the user still has to
  know to look.
- **Revoke children only, without the check in `session_access`:** an app session that expires
  is never revoked, so its children would live on.
