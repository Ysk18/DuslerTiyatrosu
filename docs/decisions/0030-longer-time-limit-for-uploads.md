# 0030. Uploads get a longer time limit than other requests

- **Status:** Accepted (Emre decided, 2026-12-06)
- **Date:** 2026-12-06
- **Deciders:** @eemreyazc (identity owner, security review)
- **Amends:** [0028](0028-limits-for-every-request.md) (only its rule "Every request ends after
  30 s", for the upload routes); the rest of 0028 stays
- **Design:** identity auth spec, section 28; `docs/security.md` SEC-OPS-10

## Context

ADR 0028 put one time limit on every request: 30 s, reading the body included
(`API_REQUEST_TIMEOUT_SECS` changes it). Caddy streams the body to the API without buffering it,
so the time a client needs to send its body counts.

In the review of #153 (point 1), @akifdundar noted that a 5 MB profile photo needs about
1.4 Mbit/s of upload to finish in 30 s. A phone on a weak mobile connection is slower, so its
upload ends in `503 timeout`. The demo runs on Wi-Fi, but staging is public and the mobile app
uploads the same photo.

## Decision

1. **The upload routes get 120 s.** `limits::UPLOAD_ROUTES` lists the routes whose body is a
   file and that set their own `DefaultBodyLimit`, by method and exact path. Today that is only
   `PUT /api/profiles/me/photo`. They get `limits::UPLOAD_TIMEOUT` (120 s, a 5 MB photo at about
   350 kbit/s); every other request keeps 30 s (`limits::REQUEST_TIMEOUT`).
2. **The upload time is never less than the general one.** If `API_REQUEST_TIMEOUT_SECS` sets
   more than 120 s, uploads get that too. A compile-time check keeps the two defaults in this
   order.
3. **No environment variable for the upload time.** The values live in named constants in
   `services/api/src/limits.rs`, used by the defaults and by the tests.
4. **A new upload route must join the list.** `services/api/tests/upload_routes.rs` compares
   `UPLOAD_ROUTES` with the contract's operations whose body is not JSON, so a missing or stale
   entry fails `cargo test`.

## Consequences

- A slow but steady photo upload is no longer cut at 30 s. A client that sends nothing still
  holds a task for at most 120 s on the photo route, and that route needs a valid access token
  before its body is read.
- Caddy needs no change: the Caddyfile sets no timeouts, and Caddy's defaults put no limit on
  reading a whole body, writing, or waiting for the API's answer.
- Whoever adds an upload route adds it to `UPLOAD_ROUTES` (`services/api/CLAUDE.md`); the guard
  test reminds them. A path with a parameter would need a template match in `limits.rs` first.
- Changing the upload time is a code change with review, not a server setting.

## Alternatives considered

- **Shrink photos in the app before upload:** helps, but every client (web, mobile, future
  ones) would have to do it, and the API would still cut any client that does not. It can still
  be added later on top of this.
- **An environment variable (`API_UPLOAD_TIMEOUT_SECS`):** one more setting to document and to
  check at start, for a value nobody needs to change per server.
- **Skipping the timeout on upload routes:** a client that opens an upload and then sends
  nothing would hold a task for ever; ADR 0028 added the limit to stop exactly that.
