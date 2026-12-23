# 0021. First Admin, web hand-off code, privacy additions and a shared rate limiter

- **Status:** Accepted, amended by [0036](0036-handoff-sessions-and-deletion-cooling-off.md)
  (a hand-off code's web session ends with the app session that issued it)
- **Date:** 2026-11-19
- **Deciders:** @eemreyazc (identity owner)
- **Amends:** [0013](0013-authentication-and-sessions.md) (privacy contract, sign-in paths),
  [0015](0015-rate-limiting-and-client-ip.md) (who uses the limiter)
- **Design:** identity auth spec, sections 6.2, 8.4, 8.6, 11.2, 11.5

## Context

After ADR 0013 was accepted, the requirements review (#67) and the design hand-off (#56) added
needs that change parts of its decision:

- The first Admin must be appointed without a route that grants Admin (FR-04.9, Must).
- The mobile app must open the web-only statistics page already logged in (FR-01.20).
- Privacy has six sections, not five, plus a switch to stay out of other people's film twin
  lists (FR-02.3, FR-02.12).
- Other areas need rate limits (verification `apply`, reports, chat), while ADR 0015 kept the
  limiter private to identity.
- A WebSocket can be registered just after its session was revoked (#58).

## Decision

1. **First Admin:** the operator runs `services/api`'s `grant_admin` binary
   (`yarn admin:grant <email>`) on the server with `DATABASE_URL`.
   - It makes a verified account Admin and is idempotent.
   - It refuses unknown or unverified e-mails.
   - No HTTP route grants Admin except an Admin's role change.
2. **Web hand-off code:** `POST /api/auth/web-handoff` (Bearer) returns a single-use code that is
   valid for 60 seconds.
   - The app opens `/stats#code=…`.
   - The web page posts the code to `POST /api/auth/web-handoff/redeem` (`Origin` checked) and
     gets a **new** web session (refresh cookie + `TokenResponse`).
   - Codes are stored like WebSocket tickets: in memory, keyed by SHA-256, never logged, and
     only in the URL fragment or a POST body.
3. **Privacy:**
   - `Scope` gains `Watchlist` (six sections).
   - `privacy_settings.use_ratings_for_twins` (default `true`) is one-way: an opted-out user is
     left out of others' twin lists, suggestions and shared favorites, but keeps their own.
   - `AccessPolicy::twin_opt_outs()` gives recommender the set, as `blocked_with` does for blocks.
4. **Shared limiter:** `identity::KeyedLimit`, `Quota` and `ClientIp` are public for every crate
   that depends on identity. It stays in identity, which every area except `catalog` already
   depends on, so it does not move to the kernel (ADR 0016).
   - It is a sliding-window log in memory (std only), not `governor` as ADR 0015 said. It gives the
     exact "N per window" of the requirements and a non-consuming `peek`, which the login failure
     rule needs ("only failures count").
5. **`/ws` re-check:** identity offers `ensure_session_active(&Actor)`. The `/ws` handler calls it
   right after `Hub::connect` and drops the socket on error.

## Consequences

- Staging and production need one manual step per database (the first Admin); the API image
  must contain the binary.
- The hand-off adds a second way to get a web session, protected by the same checks as login
  (session alive, not suspended) and by `Origin`.
- Counters and codes live in memory (single instance, as ADR 0015 already accepts).
- Areas get consistent `429` answers with `Retry-After` without writing their own limiter.

## Alternatives considered

- **First Admin from an environment variable read at startup:** a forgotten variable re-grants
  Admin on every restart.
- **First Admin via a documented SQL script:** harder to test, easy to run against the wrong
  account.
- **Hand-off code in the query string, or the access token in the URL:** both reach server and
  proxy logs and the `Referer`.
- **Reusing the app's session for the browser:** two devices would share one refresh family, so
  strict rotation would log one of them out.
- **Twin opt-out stored in recommender:** privacy settings would live in two places; identity
  keeps all of them (ADR 0013).
- **A limiter per crate:** six different behaviours and error shapes for the same NFR.
