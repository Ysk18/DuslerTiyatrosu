# 0028. Limits for every request, and a browser security policy

- **Status:** Accepted (Emre agreed, 2026-12-03); the 30 s rule is partly amended by
  [0030](0030-longer-time-limit-for-uploads.md): the upload routes get 120 s
- **Amended:** 2026-12-15 (SR-26, #279): searches get limits of their own, see Consequences
- **Amended:** 2026-12-22 (#432, #434): the web app's policy allows `'unsafe-inline'` styles and
  `data:` images for Google's sign-in button, see point 3 and Alternatives
- **Date:** 2026-12-03
- **Deciders:** @eemreyazc (identity owner, security review)
- **Amends:** [0015](0015-rate-limiting-and-client-ip.md) (limits also outside the use cases)
- **Design:** identity auth spec, section 28; `docs/security.md` SEC-OPS-06, SEC-OPS-09, SEC-OPS-10

## Context

ADR 0015 and 0021 put rate limits inside the use cases, where they can key by e-mail or user.
Only some routes have one. Staging will be public before the demo, and SEC-CAT-03 asked for a
limit on the public catalogue first. A flood from one address, a huge JSON body or a request
that never ends could still reach any route. The site also had no `Content-Security-Policy`
(SEC-OPS-06), and Google sign-in (#151) needs a specific opener policy.

The kernel is closed (ADR 0016), and `AppError` has no variant for `413` or for a timeout.

## Decision

1. **One middleware in `services/api` (`src/limits.rs`) wraps `/api` and `/ws`:**
   - A budget per client IP, 1200 requests a minute by default, on top of the per-route limits.
     It uses identity's `KeyedLimit` and `ClientIp`, so `X-Real-IP` counts only from
     `TRUSTED_PROXIES`. An IPv6 client counts per /64.
   - Request bodies are limited to 64 KiB. A route that sets its own limit keeps it (the
     profile photo: 5 MB).
   - Every request ends after 30 s.
   - `API_RATE_LIMIT_PER_MINUTE`, `API_MAX_BODY_BYTES` and `API_REQUEST_TIMEOUT_SECS`
     change the defaults.
   - Unknown `/api` paths answer `404 not_found` in the error contract.
2. **Two error codes come from `services/api`, not from `AppError`:** `payload_too_large`
   (`413`) and `timeout` (`503`). They use the same `{"error": {"code", "message"}}` shape. The
   kernel stays closed: the code that needs them is wiring, not an area.
3. **Caddy sends the CSP and COOP in production:**
   - The production Caddyfile sends a `Content-Security-Policy`: the app's own files, Google
     Identity Services, TMDB images, `blob:`, the WebSocket, and no inline script. Amended
     2026-12-22 (#432): styles allow `'unsafe-inline'` and images `data:`, because Google's
     button adds a `<style>` element, `style=` attributes and a `data:` logo; without them the
     button renders 0x0.
   - `/api/docs` gets its own policy, with its inline script allowed by hash.
   - `Cross-Origin-Opener-Policy: same-origin-allow-popups`.
   - `scripts/check-caddy-headers.sh` checks these headers in CI without a browser.
   - The dev Caddyfile has no CSP.

## Consequences

- Every route gets a limit, including routes added later, without code in their crate.
- Many users behind one address share one budget. The default leaves room for a classroom.
  `API_RATE_LIMIT_PER_MINUTE` raises it.
- One budget counts requests, not what they cost: 1200 slow searches fit in it and could hold
  all 10 database connections (SR-26). So film and people searches have a smaller budget per
  client IP (600 a minute, `limits::SEARCH_ROUTES`), catalog runs at most 3 of them at once, and
  PostgreSQL ends a query of the API after the 30 s of a request. A new public route with an
  expensive query needs the same look.
- Counters stay in memory, per instance (as ADR 0015 already accepts).
- A new external host (images, scripts, an API called from the browser) must be added to the
  Caddyfile and to the check script, or browsers block it in production but not in development.
- Clients may meet `413 payload_too_large` and `503 timeout`.

## Alternatives considered

- **Limits in Caddy** (a rate-limit plugin): needs a custom Caddy build, and Caddy cannot answer
  in the error contract.
- **`tower_governor` / `tower-http` layers:** their refusals have no error contract, and a second
  limiter would behave differently from the one every area uses (ADR 0021).
- **New `AppError` variants:** they would need a kernel change under ADR 0016, for code that only
  `services/api` uses.
- **A CSP with `'unsafe-inline'` styles:** the built app has no inline styles. Motion and React
  set styles through the CSSOM, which `style-src` does not block, so the policy needs no
  exception. Amended 2026-12-22 (#432): Google's button needs inline styles, so the exception is
  now taken. A style hash was rejected (it breaks whenever Google changes its button), and so
  were `style-src-attr` only (the button also adds a `<style>` element) and a policy for
  `/login` only (the app is one page, the first page's policy stays in force). Injected CSS
  cannot run script, and `img-src`, `font-src` and `connect-src` leave it few places to send
  data.
