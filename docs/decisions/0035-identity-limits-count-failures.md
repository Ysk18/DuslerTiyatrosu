# 0035. Identity limits count failures, per e-mail and address

- **Status:** Accepted
- **Date:** 2026-12-21
- **Deciders:** @eemreyazc (identity owner)
- **Amends:** [0015](0015-rate-limiting-and-client-ip.md) (the sentence "Limits throttle; they
  never lock an account, so an attacker cannot lock someone out" and the login rules of the
  identity auth spec, section 12); the rest of 0015 stays
- **Finding:** SR-10 of the 2026-12 security review (#263); `docs/security.md` SEC-61

## Context

ADR 0015 promises that limits throttle and never lock an account. The login failure rule broke
that promise: it counted five failures per 15 minutes per e-mail alone, from any address, and
refused even the right password once they were used up. Anyone who knows a user's e-mail could
keep that user out of password login indefinitely, refilling each slot as it expired (SR-10).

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

## Consequences

- An attacker who wants to keep someone out now needs 50 failures an hour from at least three
  addresses (each address gives 20 an hour), instead of 20 counted requests from one. That
  residual lockout is accepted (SEC-61); the owner still has existing sessions, Google sign-in
  and the password reset, and the ceiling clears an hour after the failures stop.
- One more key per e-mail and address in memory; only well-formed e-mails become keys, and the
  hourly job forgets idle ones.

## Alternatives considered

- **Let a correct password through with a known device or refresh cookie:** needs a device
  record the app does not keep, and does nothing for a first login on a new device.
- **Keep the per-e-mail rule and record the lockout as accepted:** leaves a cheap, indefinite
  lockout of any known address.
