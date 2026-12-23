# 0036. Hand-off sessions end with the app session; a deleted account's e-mail and username wait 30 days

- **Status:** Accepted
- **Date:** 2026-12-21
- **Deciders:** @eemreyazc (identity owner)
- **Amends:** [0021](0021-auth-additions.md) (point 2, the web hand-off code: the web session it
  makes) and [0020](0020-account-deletion.md) ("its e-mail address and username are free at
  once"); the rest of both stays
- **Findings:** SR-27 (#280), SR-09 (#262) and SR-29 (#282) of the 2026-12 security review;
  `docs/security.md` SEC-ID-05, SEC-WEB-12, SEC-ID-04
- **Design:** identity auth spec, sections 6.1, 7.2, 8.6 and 32

## Context

ADR 0021 lets the app open the web statistics page logged in: the app issues a 60-second code,
the browser redeems it and gets a new web session (identity auth spec, section 8.6). That session
is an ordinary one: 30 days sliding, 90 days absolute, with no link back to the app session that
issued the code.

The user tapped a statistics card, not a login form, and nothing lists sessions. Someone who logs
into the app on a shared phone, opens the statistics and logs out of the app leaves the phone's
browser logged in as them for weeks (SR-27).

The redeem's only CSRF defence was the `Origin` check, and the site's own page makes the request:
any page could send a logged-in victim to `/stats#code=<a code of the attacker's account>`. The
web page logged the victim out first and then redeemed the code, so the victim went on using the
attacker's account, where the attacker could read everything they did (login CSRF, SR-09).

ADR 0020 deletes the user row at once and frees the e-mail address and username at once. A user
who is reported, or whose suspension has ended, can delete the account and register again minutes
later under the same address and name: the blocks of the people they harassed and their sanction
history are gone, and staff see a new account (SR-29).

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
4. **A logged-in browser is never switched to another account by a link.** The web page no
   longer logs out before the redeem; the redeem carries the browser's bearer. A code of another
   user is `401` (the answer of an expired code; the code is used up and the browser keeps its
   session); a code of the same user starts no second session and answers a new access token for
   the browser's own session, without a cookie.
5. **A deleted account's e-mail address and username wait 30 days.** The deletion stores a
   tombstone in the same transaction (`identity.deletion_tombstones`): HMAC-SHA-256 hashes of the
   lowercased address and username under a key derived from `JWT_SECRET`, and the deletion time;
   nothing else. For 30 days:
   - registering the address answers `202` as for an address that has an account, and creates
     and sends nothing (the "you already have an account" mail would be wrong: there is none);
   - a Google sign-up with it is refused as one Google cannot vouch for (`409 conflict`);
   - the username is taken for the availability check, register, a username change and the name
     a Google sign-up generates.
     The hourly clean-up deletes tombstones older than 30 days. The sanction history the review
     also suggested keeping is not built.

## Consequences

- Logging out of the app, the app's refresh-token reuse detection or the end of the app session
  also logs the browser out (its next request or refresh answers `401`, its sockets close).
- A stolen app access token (the residual of SEC-ID-05) still becomes a web session, but one that
  ends with the app's logout.
- One more `EXISTS` on the parent row in the per-request session check, only for sessions with a
  parent (an indexed primary-key lookup).
- The clean-up deletes an ended parent with its children (`ON DELETE CASCADE`); they ended with it.
- A hand-off link can no longer log a browser out or plant an account in a logged-in one. A
  browser that is not logged in can still be signed in to the link's account (accepted: it has
  no session of its own to lose).
- The redeem route's `200` may now come without a cookie (the same user's code); the web is its
  only client.
- A deleted user cannot come back as the same address and name for 30 days. After that, or with
  another address and name, they still can; blocks and sanction history do not carry over.
- Only the last username is held: a user who renames before deleting frees the old name at once.
  Accepted, because a rename already frees the old name at once; holding every old name would
  change renaming for everyone (review of #435).
- A user who deletes by mistake cannot register again with that address for 30 days, and gets no
  mail saying why; the web's Google refusal reads as for an existing account (no new copy).
- Rotating `JWT_SECRET` forgets every tombstone (it also ends every session). A copy of the table
  alone cannot be checked against a list of addresses.

## Alternatives considered

- **A short fixed life for hand-off sessions (for example 24 hours, no sliding):** simpler, but
  the browser still outlives an app logout for up to a day, and the statistics page would log the
  user out mid-use the next day.
- **A "list my devices" screen:** the identity spec's non-goal; more UI, and the user still has to
  know to look.
- **Revoke children only, without the check in `session_access`:** an app session that expires
  is never revoked, so its children would live on.
- **"Continue as @name?" before redeeming in a logged-in browser:** needs new copy and a design
  frame, and a user can still click through; refusing keeps the browser as it was.
- **End the browser's old session inside the redeem and switch it:** closes the forced logout
  only, not the planting.
- **Plain SHA-256 of the address:** anyone with a copy of the table could test addresses
  against it; the server already has a secret to key it with, so no new secret is needed.
- **Keep a sanction summary keyed by the e-mail hash** (the review's suggestion): links a new
  account to a deleted one's record; left for later.
