# Uploads get 120 s instead of the 30 s request limit

**Where:** `services/api/src/limits.rs`, `services/api/tests/request_limits.rs`,
`services/api/tests/upload_routes.rs` (review of #153, point 1; ADR 0030, which amends ADR 0028's
30 s rule; identity auth spec §28).

## The timeout counts the body

The 30 s limit of `limits.rs` wraps the whole request, reading the body included, and Caddy
streams the body to the API without buffering it. A 5 MB profile photo needs about 1.4 Mbit/s
upload to finish in 30 s; on a weak phone connection it ended in `503 timeout`. The routes in
`limits::UPLOAD_ROUTES` (today only `PUT /api/profiles/me/photo`) now get 120 s (about
350 kbit/s for 5 MB); every other route keeps 30 s. Both are named constants in `limits.rs`
(`UPLOAD_TIMEOUT`, `REQUEST_TIMEOUT`), used by the defaults and the tests; the upload time has no
environment variable (ADR 0030). Caddy does not cut it sooner: the Caddyfile
sets no timeouts, and Caddy's defaults have no limit on reading a whole body, writing, or the
API's answer (`read_body`, `write`, `response_header_timeout`); only the headers (1 min), a
connection (3 s dial) and idle time limits apply, none of which a slow but steady upload meets.

**Rule:** a new route whose body is a file gets its own `DefaultBodyLimit` and an entry in
`UPLOAD_ROUTES`. `tests/upload_routes.rs` compares the list with the contract's operations whose
body is not JSON, so a missing entry fails the build's tests.

## Testing time limits without waiting

`#[tokio::test(start_paused = true)]` with a body stream that sleeps between chunks
(`slow_body` in `request_limits.rs`) runs a 150 s upload in milliseconds: the paused clock jumps to
the next timer when every task waits. It only works on a stub router (`limits::apply` around
handlers that need no database). With a real database the paused clock also jumps while a query
waits for I/O and fires the pool's timeouts.
