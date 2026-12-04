# authz-hardening Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans (this session runs
> it inline, one step at a time, because of the machine's memory limit). Steps use checkbox
> (`- [ ]`) syntax for tracking.

**Goal:** finish T-02 before the feature freeze (2026-12-10): request limits for the whole API, a
browser security policy for the production site, the fix of the known hand-off vulnerability
SEC-ID-05, a dependency audit for the Flutter app, and a security register ready for the final
review.

**Architecture:** the global limits are wiring, so they live in `services/api` (`src/limits.rs`):
one axum middleware around `/api` and `/ws`. It uses identity's shared limiter (`KeyedLimit`,
`ClientIp`; ADR 0015, 0021), so the kernel stays closed (ADR 0016). The CSP is a Caddy `header`
in the production Caddyfile, checked by a script that runs Caddy's image. The hand-off fix stores
the client kind on every session and lets only app sessions issue codes.

**Tech Stack:** Rust (axum 0.8, tower, `http-body-util`), Caddy 2, bash, GitHub Actions,
OSV-Scanner.

**Spec:** `docs/superpowers/specs/2026-11-07-identity-auth-design.md` (§7.3 transport, §8.6
hand-off, §12 limits, §19 session table, row `authz-hardening`); ADR 0015, 0021; the session
prompt (`overnight-prompts/authz-hardening.full.md`).

## Global Constraints

- Branch `feat/identity-authz-hardening` from `origin/develop`, stacked on no PR. Parts
  `--global-limits`, `--csp`, `--handoff-fix`, `--audit`, `--register`, `--docs`,
  `--review-fixes`; each merged `--no-ff` into the task branch, then pushed.
- Test-first: `test(<scope>)` commit alone, red result noted, then `feat`/`fix`.
- Cargo env: `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=4 CARGO_INCREMENTAL=0
CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0`; `free -m` ≥ 2000 MB available before a
  heavy step; Postgres 17 on `127.0.0.1:56548`.
- Errors keep the contract `{"error": {"code", "message"}}`. `kernel` is closed (ADR 0016): no new
  `AppError` variant.
- Do not weaken any per-route limit. Limit refusals log the limit's name only, never the IP.
- New SEC ids: `SEC-OPS-09`.. (SEC-OPS-08 is taken by #133); `SEC-ID-25`.. (ids up to 24 are in
  use on open branches).

## Review Focus

1. **Many users behind one address** (campus NAT, the demo room): the per-IP budget must hold a
   classroom. Default 1200 requests a minute per IP; `API_RATE_LIMIT_PER_MINUTE` raises it.
2. **IPv6 address rotation**: one host owns a whole /64, so keys are per /64 (IPv4: the address;
   IPv4-mapped IPv6: the IPv4 address). Test: two addresses of one /64 share a budget.
3. **`/ws` behind Caddy**: `/ws` sits outside `/api`, so the `TrustedProxies` extension must
   reach it, or every socket would share Caddy's address. Test: `/ws` counts per client IP.
4. **The photo upload** (`PUT /api/profiles/me/photo`, up to 5 MB) must not get `413` from the
   JSON limit. Test: a 200 KiB image body is not `payload_too_large`.
5. **A chunked JSON body** (no `Content-Length`) larger than the limit must also be cut off at
   the limit and answer `413`. Test: a streamed body.

---

### Task 1: `--global-limits` (services/api)

**Files:**

- Create: `services/api/src/limits.rs`, `services/api/tests/request_limits.rs`
- Modify: `services/api/src/lib.rs` (`app()`), `services/api/src/state.rs` (field),
  `services/api/src/config.rs` (env), `services/api/src/main.rs` (sweep every minute),
  `services/api/Cargo.toml` (`http-body-util` as a normal dependency),
  `infra/deploy/.env.example`, `.devcontainer/compose.yaml` (only if a dev value is needed: no)

**Interfaces (produces):**

- `pub struct RequestLimitSettings { pub per_ip_per_minute: u32, pub max_json_body_bytes: usize, pub timeout: Duration }`
  with `Default` = 1200 / 64 KiB / 30 s.
- `#[derive(Clone)] pub struct RequestLimits` with `new(RequestLimitSettings)`, `Default`,
  `retain_recent(&self)`, `settings(&self) -> RequestLimitSettings`.
- `pub fn apply(router: Router, limits: RequestLimits) -> Router` (the middleware; `app()` calls it
  on `nest("/api") + /ws`, inside the `TrustedProxies` extension and the trace layer).
- `AppState.request_limits: RequestLimits` (pub, default in `AppState::new`; `main` replaces it
  with the configured one, as it does `state.catalog`).
- `Config.request_limits: RequestLimitSettings` from `API_RATE_LIMIT_PER_MINUTE`,
  `API_MAX_JSON_BODY_BYTES`, `API_REQUEST_TIMEOUT_SECS` (unset → default; set but not a positive
  integer → refuse to start).

**Behaviour:**

1. Per-IP budget: `KeyedLimit::new("api_per_ip", Quota::per_minute(n))`, key from `ClientIp`
   (masked as in Review Focus 2). Refusal: `AppError::RateLimited` → `429` + `Retry-After`.
2. Body: for a request whose `Content-Type` is JSON (`application/json` or `+json`), a
   `Content-Length` over the limit answers `413` at once; otherwise the body is read through
   `http_body_util::Limited` and a body over the limit answers `413`. The answer is the error
   contract with code `payload_too_large` (built in `limits.rs`, since `AppError` has no 413).
   Other content types pass untouched (the photo route keeps `DefaultBodyLimit::max(5 MB)`;
   `JsonBody` refuses a non-JSON type before it reads a byte).
3. Timeout: `tokio::time::timeout` around the inner service (body read included); elapsed →
   `503`, code `timeout`, message "the request took too long". `/ws` answers its upgrade at once,
   so the open socket is not cut. Dropping a handler at an `.await` is what already happens when
   a client disconnects, so no new failure mode.

- [ ] **Step 1: failing tests** in `services/api/tests/request_limits.rs` (test state with
      `state.request_limits = RequestLimits::new(settings with per_ip_per_minute: 3)`, requests with
      `ConnectInfo` set by hand):
  - `the_per_ip_limit_answers_429_with_retry_after` (4th `GET /api/health` → 429, code
    `rate_limited`, `Retry-After` in 1..=60)
  - `a_spoofed_x_real_ip_from_an_untrusted_peer_gets_no_fresh_budget` (peer 198.51.100.7, a new
    `X-Real-IP` each time → 4th is 429)
  - `a_trusted_proxy_keys_by_x_real_ip` (peer in `TRUSTED_PROXIES`, two `X-Real-IP`s → separate
    budgets)
  - `addresses_of_one_ipv6_64_share_a_budget`
  - `the_ws_upgrade_counts_per_client_ip` (`GET /ws` without ticket: 401 ×3, then 429, behind a
    trusted proxy with one `X-Real-IP`; another `X-Real-IP` still gets 401)
  - `an_oversized_json_body_answers_413` (Content-Length path) and
    `an_oversized_streamed_json_body_answers_413` (chunked path); both code `payload_too_large`
  - `a_json_body_under_the_limit_reaches_the_route` (422/401 from the route, not 413)
  - `the_photo_upload_keeps_its_own_limit` (logged-in `PUT /api/profiles/me/photo` with a
    200 KiB `image/jpeg` body → not 413 `payload_too_large`)
  - `a_slow_request_answers_503_timeout` (`limits::apply` on a test router with a sleeping
    handler, `tokio::time::pause`)
  - `config.rs`: `request_limits_default_and_read_from_the_environment`,
    `invalid_request_limits_refuse_to_start`
- [ ] **Step 2:** run them; expected red: does not compile (no `api::limits`,
      `AppState.request_limits`, `Config.request_limits`). Commit `test(api): …`.
- [ ] **Step 3:** implement; run `cargo test -p api` green. Commit `feat(api): …`.
- [ ] **Step 4:** checks (fmt, clippy, workspace tests, schema boundaries); docs rows for the env
      example; merge `--no-ff`, push.

### Task 2: `--csp` (infra/caddy, CI)

**Files:**

- Modify: `infra/caddy/Caddyfile`; `.github/workflows/ci.yml` (new job `caddy`, or a step in
  `js` after the build)
- Create: `scripts/check-caddy-headers.sh` (+ its fixture in a temp dir)

**Policy (site):** `default-src 'self'; script-src 'self' https://accounts.google.com/gsi/client;
style-src 'self' https://accounts.google.com/gsi/style; img-src 'self' blob:
https://image.tmdb.org; font-src 'self'; connect-src 'self' wss://{host}
https://accounts.google.com/gsi/; frame-src https://accounts.google.com/gsi/; object-src 'none';
base-uri 'none'; form-action 'self'; frame-ancestors 'none'` plus
`Cross-Origin-Opener-Policy: same-origin-allow-popups`. `/api/docs` (Swagger UI from unpkg with
one inline script) gets its own policy with the inline script's `sha256`. Hosts found in code:
TMDB images (`image.tmdb.org`, posters and provider logos); profile photos are served by the API
(`/api/profiles/{u}/photo`, same origin), the photo crop uses `blob:` URLs. The dev Caddyfile is
left alone (Vite's hot reload injects inline scripts).

- [ ] **Step 1: failing check**: the script starts `caddy:2-alpine` with the Caddyfile,
      `SITE_ADDRESS=:80` and a fixture `/srv` (or the built `apps/web/dist`), then asserts each
      directive above, COOP, the existing headers, and that the `/api/docs` hash matches the inline
      script in `services/api/src/openapi.rs`; with a dist folder, it also fails on inline `<script>`
      or `style=` in `index.html`. Commit `test(infra): …`; run it → red (no CSP header).
- [ ] **Step 2:** add the headers; run the script with the built app → green. Commit
      `feat(infra): …`. CI job; merge, push.

### Task 3: `--handoff-fix` (identity, SEC-ID-05)

**Files:**

- Create: `db/migrations/<ts>_identity_add_session_client.sql`
  (`client text NOT NULL DEFAULT 'web' CHECK (client IN ('web', 'mobile'))`; old sessions count
  as web: fails closed, nothing is in production)
- Modify: `crates/identity/src/service/sessions.rs` (`pub enum SessionClient { Web, Mobile }`,
  `start_session(.., client: SessionClient, proof)`, `pub async fn login_from(&self, client:
SessionClient, input: LoginInput)`; `login(input)` = web), `store/sessions.rs`
  (`insert_session` takes the client; `client_of(conn, session) -> Option<SessionClient>`),
  `service/ws.rs` (`issue_web_handoff` becomes `async`; a non-mobile session → `NotFound`
  before the limit is counted; redeem starts a `Web` session), `http/auth.rs` (login passes
  `Transport::of(&headers)`), `testing.rs` (`log_in_mobile`), `services/api/src/lib.rs`
  (`/api` fallback → `AppError::NotFound`, so a web session's answer equals a missing route's)
- Test: `crates/identity/tests/web_handoff.rs`, `services/api/tests/auth_http.rs`

**Why not the fallback (cap the new session):** sessions can record their client cheaply, and a
capped session would still turn a stolen token into a fresh refresh family.

- [ ] **Step 1: failing tests**: identity `a_web_session_cannot_issue_a_code` (`NotFound`, and no
      limit counted: 11 tries then a mobile session of the same user still issues),
      `a_mobile_session_issues_a_code_that_redeems_once`, `a_session_of_before_the_migration_counts_as_web`
      (row inserted without `client`); existing hand-off tests switch to `log_in_mobile`. HTTP:
      `a_web_session_gets_the_answer_of_a_missing_route` (status and body equal to `POST
/api/auth/no-such-route`), `a_mobile_login_issues_a_code` (`X-Client: mobile`). Red: compile
      error (`log_in_mobile`) and/or the web session got `200`.
- [ ] **Step 2:** implement; green; `yarn api:generate` (no route/DTO change expected: check no
      diff). Merge, push.

### Task 4: `--audit` (CI)

- `audit.yml` already runs `cargo audit` (whole `Cargo.lock`) and `yarn npm audit --environment
production` (shipped JS). Add job `dart`: OSV-Scanner (Google's action, no account or key) on
  `apps/mobile/pubspec.lock`. Run it locally once. Register: SEC-50 updated.

### Task 5: `--register` (docs)

Walk every row of `docs/security.md`; list in the PR each `planned (…)` row with its PR (open or
missing); find rows without a named test and threats without a row; add this session's rows
(`planned (authz-hardening)`): global limits, body and timeout, CSP + COOP, SEC-ID-05 fix, Flutter
audit, admin-area CSRF story (Bearer only, no cookie: SEC-100 covers it, write it down). Never mark
`done` what is not on `develop`.

### Task 6: `--docs`

`docs/deployment.md` (three variables, CSP notes and how to add a host, the check script),
`services/api/CLAUDE.md` (`limits.rs`, the fallback), `crates/identity/CLAUDE.md` (session
client, hand-off rule), root `CLAUDE.md` command table (the Caddy check), spec §28 (choices) and
§8.6 (vulnerability fixed), dev log.

### Task 7: `--review-fixes`

A fresh whole-branch review (`superpowers:requesting-code-review`); fix what holds up, test-first.
