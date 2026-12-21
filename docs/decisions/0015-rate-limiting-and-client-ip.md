# 0015. Rate limiting and the client IP behind Caddy

- **Status:** Accepted, amended by [0021](0021-auth-additions.md) and
  [0035](0035-identity-limits-count-failures.md) (login failures count per e-mail and address,
  with a ceiling per e-mail; the per-IP auth rules count only failures or fit a classroom) and
  [0038](0038-undo-an-unwanted-google-link.md) (wrong passwords on change and deletion count per
  session, with a ceiling per user)
- **Date:** 2026-11-07
- **Deciders:** @eemreyazc

## Context

The Security NFR requires rate limiting. Auth routes need limits per IP and per account (e-mail
or user), and some limits must stay silent (password reset still answers `202`) so they do not
reveal whether an account exists. Behind Caddy every TCP connection comes from the proxy, so the
API must learn the real client address without trusting headers a client can forge. The API runs
as a single instance.

## Decision

- A small keyed limiter, `identity::RateLimiter`, built on **`governor`**, in memory. A use case
  checks its rules at the start (`limits.check(Rule::…, key)?`) and refusals become
  `AppError::RateLimited { retry_after_secs }` (`429` + `Retry-After`). Limits per route are in
  the identity auth design (section 12).
- Limits throttle; they never lock an account, so an attacker cannot lock someone out.
- **Client IP:** Caddy sets `header_up X-Real-IP {remote_host}` (overwriting any client value)
  for `/api/*` and `/ws`. The API trusts `X-Real-IP` only when the TCP peer is inside
  `TRUSTED_PROXIES` (CIDR list; unset = trust none) and otherwise uses the peer address.
  `X-Forwarded-For` is never read. `identity::ClientIp` is the extractor.
- The limiter lives in `identity` until a second area needs one; moving it to `kernel` follows
  ADR 0016.

## Consequences

- Per-account limits are possible because limits run inside use cases, after the body is parsed.
- Counters reset on restart and are per instance. If the API ever runs as several instances,
  counters (and WebSocket tickets) move to PostgreSQL or Redis; the `RateLimiter` interface stays.
- `main.rs` must serve with `into_make_service_with_connect_info::<SocketAddr>()`.
- Changing the proxy setup (e.g. a CDN in front of Caddy) requires updating `TRUSTED_PROXIES` and
  the Caddyfile together.

## Alternatives considered

- **`tower_governor` layer:** least code, but keys only on request metadata (IP, headers), so no
  per-e-mail limits, and silent limits are awkward.
- **PostgreSQL counters:** survive restarts and multiple instances, but add a write per request
  for a single-instance deployment.
- **Reading `X-Forwarded-For`:** the leftmost value is client-controlled; trusting it lets
  anyone pick their own rate-limit key.
