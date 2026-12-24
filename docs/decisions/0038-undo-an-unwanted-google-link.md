# 0038. The owner can undo an unwanted Google link: a reset removes it, Disconnect ends the other sessions

- **Status:** Accepted
- **Date:** 2026-12-21
- **Deciders:** @eemreyazc (identity owner)
- **Amends:** [0027](0027-link-google-without-password.md) (the way back from a link the owner
  did not make, and its rate limit), [0037](0037-staff-role-confirmation-and-verify-with-password.md)
  (how wrong role-change confirmations are counted) and
  [0015](0015-rate-limiting-and-client-ip.md) (the password change and account deletion rules);
  the identity auth spec, sections 6.1, 12 and 27
- **Amended:** 2026-12-23 (SR-03, #256): the role change limit in Decision 6 is 10 an hour per
  Admin, no longer 30 (`docs/security.md` SEC-ID-18)
- **Findings:** SR-01 (#254) of the 2026-12 security review; `docs/security.md` SEC-ID-21,
  SEC-68, SEC-ID-05, SEC-ID-03, SEC-ID-18, SEC-ID-24

## Context

ADR 0027 lets a session link a Google account without a password and accepts the residual risk
that a stolen access token links the thief's Google account. It rests on the owner being able to
undo the link after the notice E-05: "disconnect Google, then change the password (other
sessions end), or reset it". The review showed that the thief could block or outrun every step:

- Link and unlink shared one budget per user (10 an hour), counted before the token was checked
  and also for a repeated link. Any session of the account could hold Disconnect at `429`.
- Password change and account deletion counted 5 attempts per 15 minutes per user, so the
  thief's wrong passwords held the owner's change, and the last way out, at `429` too.
- No action removed the link and ended the sessions together. Unlink ended no session; change,
  reset and "log out of all devices" ended sessions but kept the link. A Google sign-in through
  the link started a new session at once, also an app session with a 90-day refresh token
  (SEC-ID-05).

## Decision

1. **A password reset removes the user's Google link** in the transaction that revokes every
   session. The reset link proves the inbox, which outranks any session; a link someone else
   made with a session would otherwise sign them in again at once. A Google sign-in racing the
   reset re-checks the link under the user row lock and gets no session.
2. **Disconnect (unlink) ends every other session of the user** in its own transaction and
   publishes them in one `SessionsRevoked` after commit, so their sockets close. The session that
   disconnects stays, and so does the app session it came from when a hand-off code made it
   (ADR 0036: revoking the parent would end the browser that pressed Disconnect). When nothing
   was linked, nothing ends.
3. **Link and unlink check the caller's session again under the user row lock**, as a password
   change does (SR-31). A thief's request resolved before the owner's Disconnect cannot link
   again after it.
4. **Unlink has no rate limit of its own.** It removes one row and is idempotent; the budget per
   address of ADR 0028 still applies. A **link attempt counts per session** (10 an hour, every
   attempt), so repeats and junk tokens cost no other session anything, and a **new link counts
   per user** (10 an hour, counted just before the row is written and given back if the write
   fails), which bounds the notices E-05 as before. A repeated or refused link never counts there.
5. **Wrong confirmations count per session.** A wrong current password on a password change, a
   wrong password (or Google confirmation) on account deletion and on a staff role change share
   one budget per session: 5 in 15 minutes. A ceiling per user, 50 an hour from all sessions,
   stops a guesser who opens many sessions (a linked Google account or hand-off codes make
   them). Both count before the check and are given back when it is right (only failures count),
   like login's rules (ADR 0035). One session reaches at most 20 failures an hour, under the
   ceiling.
6. **Password changes stay limited per user** (5 in 15 minutes, each mails E-04), but now counted
   only once the current password is right: only someone who knows the password can use it up.
   Account deletion has no rule of its own besides point 5; the role change keeps its 30 an hour
   per Admin (SEC-ID-18).

The notice E-05 keeps its text: "disconnect Google, then change your password; if you can't log
in, reset it" is now true. Disconnect alone ends the thief's sessions; the password change
matters when the password was phished; the reset does both and removes the link.

## Consequences

- The owner can always get rid of a link they did not make: Disconnect and reset cannot be held
  at `429` by another session, and neither leaves a way back for the thief's Google account.
- Disconnect logs out the user's other devices. Both clients say so in the toast ("Google
  disconnected. Other devices were logged out.").
- A reset disconnects Google, also for an account made with Google that uses the reset to set
  its first password. The user connects Google again in Account (E-05 is sent), or, for a Gmail
  or Workspace address, the next Google sign-in links it again (auto-link, which also sends E-05).
- **Residual:** whoever holds a session can disconnect Google and so end the owner's other
  sessions while keeping their own. Such a session can already end every session with "Log out
  of all devices"; disconnecting needs a link, and making one again sends E-05 and counts in the
  account's ten new links an hour. The owner's reset ends it.
- **Residual:** 50 wrong confirmations an hour from three or more sessions still throttle the
  password change, deletion and role change of the account for up to an hour. A reset is not
  affected and ends those sessions.
- Two rules fewer to keep (`account_delete_per_user`, `admin_role_confirmation_failures_per_admin`)
  and four new ones (`confirm_failures_per_session`, `confirm_failures_per_user`,
  `google_link_per_session`, `google_new_link_per_user`); the hourly job forgets idle keys of all
  of them.

## Alternatives considered

- **A "this wasn't me" link in E-05** that removes the link and ends every session without a
  login (the review's suggestion): a second single-use token in a mail, with its own page in
  both clients. The reset already does the same from the same inbox. Not built now.
- **A nonce for Google ID tokens and separate OAuth clients per environment:** they answer other
  findings (SR-30), not this one.
- **Password change also removes the link:** a user who changes the password for another reason
  would lose Google without asking. Disconnect and reset are the actions that mean "not this
  Google account".
- **Detach the browser from its app session on Disconnect,** as a password change does (ADR 0036):
  a password change proves the password; a Disconnect proves nothing, so a stolen browser
  session would outlive the app session it came from.
- **Keep the per-user counting and only raise the limits:** the thief refills any shared budget
  as slots free up; only keys the thief cannot reach help.
