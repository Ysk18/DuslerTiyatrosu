# 0035. Identity limits count failures, per e-mail and address

- **Status:** Accepted
- **Date:** 2026-12-21
- **Deciders:** @eemreyazc (identity owner)
- **Amends:** [0015](0015-rate-limiting-and-client-ip.md) (the sentence "Limits throttle; they
  never lock an account, so an attacker cannot lock someone out" and the login rules of the
  identity auth spec, section 12); the rest of 0015 stays
- **Findings:** SR-10 (#263), SR-07 (#260), SR-33 (#286) and SR-28 (#281) of the 2026-12
  security review; `docs/security.md` SEC-61, SEC-69, SEC-ID-23, SEC-ID-30

## Context

ADR 0015 promises that limits throttle and never lock an account. The login failure rule broke
that promise: it counted five failures per 15 minutes per e-mail alone, from any address, and
refused even the right password once they were used up. Anyone who knows a user's e-mail could
keep that user out of password login indefinitely, refilling each slot as it expired (SR-10).

The per-IP rules counted every request, valid or not: 10 logins a minute, 30 refreshes a minute,
5 registrations an hour, 10 forgot and 10 resend requests an hour (silent). ADR 0028 sized the
global budget for a classroom behind one address (campus NAT, the demo), but these rules were
left as they were. One machine on that address could close login, token refresh, sign-up and
reset mail for everyone behind it with 40 requests a minute, and without any attacker the sixth
registration of a class got `429` (SR-07).

## Decision

1. **Login failures count per e-mail and client address together** (`LoginFailuresPerEmailIp`:
   5 failures per 15 minutes; the address is `identity::ip_limit_key`, an IPv6 client by its
   /64). Someone else's failures from another address no longer refuse the owner's password.
2. **A ceiling per e-mail across all addresses** (`LoginFailuresPerEmail`: 50 failures an hour)
   still stops a guesser who spreads over many addresses. Once it is reached the e-mail is
   throttled from every address until failures leave the hour.
3. Both rules count before the password is verified (concurrent guesses cannot overshoot) and
   are given back after correct credentials, so only failures count. A refused attempt counts in
   none of them (`RateLimiter::check_all`). The suspension notice's password proof shares them.
4. **Per-IP login and refresh count only failures.** Login per IP (30 failures a minute) is
   counted and refunded with the rules above; refresh per IP (30 failures a minute) is counted
   before the token lookup and given back after a rotation, so an unknown, used or expired
   token counts and a successful rotation never does. The suspension notice's refresh-token
   proof does the same.
5. **Register, forgot and resend allow 30 an hour per IP**, a classroom; the per-e-mail budgets
   (3 an hour) limit the mail each address gets.
6. **A per-IP refusal answers `429`** with `Retry-After`, also on forgot and resend, so the user
   knows to wait. Only per-e-mail refusals stay silent (still `202`): they are the ones that would
   tell whether an account exists.

Decided with the same review, for Google sign-up (identity auth spec, section 27):

7. **Google creates an account only for an address it vouches for** (`gmail.com`, or the
   token's `hd` equals the address's domain), as auto-link already required (SEC-ID-23).
   Otherwise the sign-in answers the same `409` as a refused auto-link, with or without an
   account, and deletes nothing: a pending registration of the address stays. A Google account
   on such an address can still be linked in Account and then sign in (SR-33).
8. **A generated username is neutral:** `cinema_` and eight random digits, not the e-mail's
   local part, which with `@gmail.com` was the login address (SR-28). The choose-username step
   (W-AUTH-06 / M-AUTH-06) still lets the user keep it or pick a readable name.

## Consequences

- An attacker who wants to keep someone out now needs 50 failures an hour from at least three
  addresses (each address gives 20 an hour), instead of 20 counted requests from one. That
  residual lockout is accepted (SEC-61); the owner still has existing sessions, Google sign-in
  and the password reset, and the ceiling clears an hour after the failures stop.
- Login's per-IP rule is counted before the password hash, so 30 failed logins a minute from one
  address make every login from that address wait up to a minute (accepted, SEC-61). Refresh
  does not share this: a refresh token is one indexed lookup, so refresh and the suspension
  notice try it first and count only a token that does not work (review of #435).
- Successful logins have no limit of their own (accepted, SEC-61): at most 5 run at once per
  e-mail and address, and the global per-IP budget (ADR 0028) caps the rest.
- One more key per e-mail and address in memory; only well-formed e-mails become keys, and the
  hourly job forgets idle ones.
- A classroom behind one address can log in, refresh, sign up and ask for mails during the demo.
  Spraying passwords from one address is still capped at 30 failures a minute, and a flood of
  sign-ups or mails from one address at 30 an hour; the global budget (ADR 0028) covers the rest.
- A Google account on an address Google does not vouch for (a consumer Google account on a work
  or school address) can no longer sign up with one click: the user registers with the e-mail
  and connects Google in Account. A former holder of the address can no longer make the account
  that the real owner would later reset and share with them.
- New Google users who keep the suggestion are `cinema_…` until they rename themselves; the
  handle no longer ties a pseudonymous cinema to a real address.
- Forgot and resend can now answer `429`. Both clients already show the wait for it (they did
  for the reset and the resend button).

## Alternatives considered

- **Let a correct password through with a known device or refresh cookie:** needs a device
  record the app does not keep, and does nothing for a first login on a new device.
- **Keep the per-e-mail rule and record the lockout as accepted:** leaves a cheap, indefinite
  lockout of any known address.
- **Key refresh by the presented token or session:** a junk token has no session to key by, so
  junk would need a per-IP rule anyway; counting failures per IP covers both.
- **Lift the per-IP rules for the campus address only:** needs the address in configuration and
  leaves every other shared network (dormitories, mobile carriers) with the problem.
