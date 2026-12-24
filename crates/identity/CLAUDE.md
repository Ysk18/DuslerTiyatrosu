# `identity` crate

Accounts, sessions, roles, privacy, blocking, verified accounts and admin. (Reports live in
`moderation`, #40.)

**Pitfalls found in auth-core:** compare `citext` columns with `$1::citext` (a `text` bind
makes the comparison case-sensitive); integration tests that assert on another crate's logs
need `tracing-test`'s `no-env-filter` feature; `FixedClock` does not follow the database's
`now()`, so advance it past SQL fixtures. Found in auth-recovery: take the `users` row lock first
in any transaction that also touches the user's sessions or tokens (`users::lock`,
`lock_against_delete`, `lock_for_delete`), or it can deadlock with account deletion's cascade;
race tests park requests on a held row lock and poll `pg_stat_activity` (`tests/common`). Found in admin-api: a
role change locks the acting Admin's row with the target's (`users::lock_many_for_update`, id order,
no deadlock) and reads the Admin's role again under the lock; the admin path parameter of a user
is `{id}`, the name #114's verification routes use at the same position (axum refuses two names).

- **Plan:** T-01 Authentication, T-02 Authorization & Security, T-03 Verified Accounts, T-04 Admin Panel (API)
- **Owner:** @eemreyazc; `src/verification/` (T-03) is owned by @Ysk18
- **Layer:** 1 (see the layer graph in `/CLAUDE.md`)
- **May depend on:** `kernel` (already in `Cargo.toml`; do not add crates from the same or a higher layer)
- **Used by:** every area crate except `catalog`
- **Design:** `docs/superpowers/specs/2026-11-07-identity-auth-design.md` (read it before changing auth);
  ADRs 0013 (auth and sessions), 0014 (e-mail), 0015 (rate limiting), 0016 (closed kernel),
  0020 (account deletion), 0021 (first Admin, web hand-off code, privacy additions, shared limiter),
  0022 (`JsonBody`), 0023 (account deletion steps of other areas), 0027 (link Google without a
  password, notice e-mail), 0036 (hand-off sessions end with the app session; a deleted account's e-mail and username wait
  30 days), 0037 (staff role changes and e-mail verification need the password), 0038 (a reset
  removes the Google link, Disconnect ends the other sessions, wrong confirmations count per
  session)
- **Plan:** `docs/superpowers/plans/2026-11-07-identity-auth.md` (sessions auth-core, auth-recovery, auth-google; auth-passkey is not built, ADR 0032);
  auth-recovery: `docs/superpowers/plans/2026-11-19-identity-auth-recovery.md`

## Layout

`domain.rs` pure rules (unit tests next to them) · `store.rs` SQL on the `identity` schema only ·
`service.rs` use cases, the only door other crates use · `http.rs` routes + `ApiDoc`. Split a
file into a folder (`store/`, `http/`) when it grows; keep the four roles. Helpers owned by this
crate: `mail.rs` (`Mailer`), `rate_limit.rs` (`RateLimiter`, `ClientIp`), `tokens.rs` (JWT and
random tokens), `policy.rs` (`AccessPolicy`), `testing.rs` (feature `test-util`).

## Owns

- Schema `identity`: `users`, `sessions`, `refresh_tokens`, `email_tokens`, `suspensions`
  (auth-core); `oauth_identities` (auth-google); `privacy_settings` (six sections + `use_ratings_for_twins`), `blocks`
  (authz-policy); `role_changes` (admin-api); `verification_requests` (T-03); `deletion_tombstones`
  (ADR 0036). Reports are
  `moderation.reports` (#40). Migrations: `db/migrations/*_identity_*.sql`. Seed:
  `db/seed/010_identity_users.sql` (fixed demo ids). `users.country` (ISO 3166-1 alpha-2,
  `TR` by default; #75).
- Routes: `/api/auth/*` (incl. `DELETE /api/auth/account`, `/api/auth/web-handoff`,
  `/api/auth/google`, `/api/auth/google/link`),
  `/api/users/*`, `/api/admin/*`, `/api/verification/*` (list in the spec, section 9)
- Binary: `services/api` `grant_admin` (first Admin, FR-04.9) calls `identity::Operator`
- Jobs (hourly): delete expired refresh/e-mail tokens and challenges, delete accounts unverified
  for 7 days, delete deletion tombstones older than 30 days, sweep WebSocket tickets, hand-off codes and idle rate-limit keys
- Events: publishes `UserBlocked`, `UserSuspended`, `SessionsRevoked` (also on account
  deletion), and `VerificationDecided` after each approval, rejection and revocation
  (`VerificationService::with_events`; nothing for a refused or lost decision); listens to nothing
- Environment: `JWT_SECRET`, `PUBLIC_BASE_URL`, `SMTP_URL`, `MAIL_FROM` (bare address; sender
  name "Solaris Team"), `GOOGLE_CLIENT_IDS`, `TRUSTED_PROXIES` (spec, section 14)

## Public API

Available since auth-core; signatures are fixed by the spec (sections 10–11). Password
forgot/reset (`POST /api/auth/password/forgot`, `/reset`) is live since auth-recovery; it changes
nothing for other areas (a reset publishes `SessionsRevoked` like every revocation).

- `kernel::Actor` / `Option<Actor>` extractors, resolved lazily through `IdentityService` as
  `kernel::ActorResolver`. Other crates take `actor: Actor` and never parse tokens. Mark such
  handlers `security(("bearer" = []))`; `services/api/tests/protected_routes.rs` checks them.
- `IdentityService::policy() -> AccessPolicy`: `ensure_can_view(viewer, owner, Scope)`,
  `visible_owners(viewer, owners, Scope)`, `is_blocked(a, b)`, `ensure_not_blocked(a, b)`,
  `blocked_with(user)`, `blocks_of(user)` (only whom `user` blocked: for showing `user` their own
  choice, never to tell anyone they were blocked; chat's SR-16), `is_suspended(user)`, `suspended_now()` (every suspended user, for
  aggregates such as a film's average, FR-08.7), `suspended_among_on(conn, users)` (which of the users are
  suspended, on the caller's connection: chat's room succession, SR-42), `twin_opt_outs()` (FR-02.12), and
  `ensure_can_view_in_tools(viewer, owner, Scope)` for the moderation and admin tools only.
  `Scope` has six sections (`Watchlist` included). All rules are real since authz-policy
  (spec §11.2, checked by `tests/policy_table.rs`): the owner sees their own; a suspended
  owner, a block either way and the stricter of section and profile level hide (`NotFound`);
  **staff follow the same rules when browsing** and see everything only through
  `ensure_can_view_in_tools` (FR-02.4). Never call `ensure_can_view_in_tools` on a browsing
  route. Moderation's sources take their snapshot with it when a report is filed, but a staff
  member's own report asks as a user (SR-19, #425): staff cannot report content hidden from
  them while browsing. Unverified accounts are `NotFound` for the policy, as for blocking.
- Privacy preview (BG-ID-06, W-PRIVACY-01): `GET /api/users/me/privacy/preview?viewer=visitor|logged_in|match`
  (`privacy_preview`) answers which parts of the caller's own cinema that kind of viewer would see,
  from `domain::preview`, which applies `domain::access` (no block, owner not suspended). It reads
  only the caller's settings; `tests/privacy.rs::preview_agrees_with_access_policy` keeps it equal
  to `AccessPolicy`. No limit (reads only the caller's own row).
- Blocks and privacy (authz-policy): `block(actor, user)`, `unblock`,
  `blocked_users(actor, page)`; `privacy(actor)`, `change_privacy(actor, PrivacyChange)`.
  Routes `GET /api/users/me/blocks`, `PUT`/`DELETE /api/users/me/blocks/{user_id}`,
  `GET`/`PATCH /api/users/me/privacy` (spec §25). Blocking never reveals a block: `204` for any
  verified account but oneself (also one that blocked the caller), `404` only for an unknown
  or unverified one; the two directions are independent rows.
- `IdentityService::suspend(by, user, reason, ends_at)` (FR-02.10, FR-04.4, FR-15.7):
  service only; moderation (#124) and admin-api add the routes. Moderator: an end at most 30
  days ahead; Admin: any end or none; staff targets and oneself `Forbidden`; an unknown or
  unverified target `NotFound` (as for the policy); already suspended `Conflict`. Locks the
  user row first; publishes `UserSuspended`; deletes no session (the next request answers
  `account_suspended`).
- `IdentityService::redeem_ws_ticket(&str) -> Result<Actor, AppError>` for the `/ws` handshake
  and `ensure_session_active(&Actor)`, which `/ws` calls right after `Hub::connect` (spec §8.4).
  `sweep_ws_tickets()` is called by the hourly job.
- `IdentityService::usernames(&[UserId]) -> HashMap<UserId, String>`: current names for the
  `*_name` snapshots of ADR 0020 and for showing names; ids without an account are missing.
- `IdentityService::staff_user_cards(&Actor, &[UserId]) -> HashMap<UserId, StaffUserCard>`
  (BG-STAFF-04, for moderation's author card and history header): username, role, join date,
  every suspension ever given and whether one is active now, for verified accounts only. Moderator
  or Admin (`Forbidden` below); repeated ids count once, more than 100 distinct ids is `Internal`
  (a caller bug). No e-mail and no suspension reasons (SEC-MOD-09).
- `IdentityService::user_id_by_username(&str) -> UserId`: the reverse, for links that carry a
  username (a visited cinema, FR-07.8); verified accounts only, any case, `NotFound` otherwise.
  Check what the viewer may see with `AccessPolicy` afterwards.
- `KeyedLimit`, `Quota`, `ClientIp`, `TrustedProxies`: the rate limiter for every crate (usage
  below). Identity's own rules: `RateLimiter` / `Rule`. JSON request bodies: `kernel::JsonBody` (ADR 0022).
- `mail::{Mailer, Mail, SmtpMailer, MemoryMailer}`; `jobs::cleanup`; `Operator` (first Admin,
  `services/api` binary `grant_admin`; the staging demo accounts of `staging_demo_seed`:
  `admin_by_email`, `demo_password_hash` (the password rule, then argon2id) and
  `set_demo_passwords` (every demo account, promoted ones too, ends their sessions; returns
  `DemoPasswords` naming the staff ones); never reachable from a route).
- `identity::testing` (feature `test-util`): `test_service`, `service_with_mailer`,
  `test_config`, `register_and_verify`, `log_in` (an `Actor` with a real web session),
  `log_in_mobile` (an app session, the only kind that issues hand-off codes), `link_token`,
  `subscribe` (domain events), `FixedClock`, `suspend(db, user)`, `set_role(db, user, role)`,
  `block(db, blocker, blocked)`, `set_privacy(db, user, Scope, PrivacyLevel)`,
  `opt_out_of_twins(db, user)`, `set_password(db, user, password)`, `Matches` (a `RelationshipLookup`: bind it with
  `svc.bind_relationships(Arc::new(matches.clone()))`, then `matches.add(a, b)`),
  `user(db)` (a verified account without a password, for other areas' foreign keys; no tokens). Add
  `identity = { workspace = true, features = ["test-util"] }` under `[dev-dependencies]`.
- `RelationshipLookup` trait (`are_matched`, `matched_among`): `recommender::MatchLookup`
  (pool only, no cycle) is bound in `services/api/src/state.rs` with
  `IdentityService::bind_relationships` (once; every clone sees it). Unbound, `matches_only`
  behaves like `private` (fails closed).
- Anonymous form checks (`service/checks.rs`; they tell nothing the form's own submit would
  not): `GET /api/users/username-available?username=` (`username_available`, BG-ID-01;
  `Rule::UsernameCheckPerIp`, 60 a minute; `available` + `reason` `invalid_format` / `reserved` /
  `taken`; a caller's own current name is available; an unverified account's name is taken;
  format problems answer without a query; a missing parameter is `422`) and
  `POST /api/auth/password-strength` (`password_strength`, BG-ID-02; `Rule::PasswordStrengthPerIp`,
  60 a minute; `domain::password_strength` is the one judgement, `check_password` wraps it, so the
  preview and register/reset/change never disagree; the e-mail and username are hints only, capped
  at 254 and 30 characters; nothing stored) and `POST /api/auth/password/reset/check`
  (`check_reset_link`, BG-ID-03; the token in the body, never the URL; `204` or reset's `422`; it
  never uses up or extends the link and shares `Rule::ResetPerIp`, 30 a minute).
- Suspension notice (BG-ID-04, W-AUTH-09, M-AUTH-08): `POST /api/auth/suspension`
  (`suspension_notice`, `service/notice.rs`) gives a suspended user the reason, start and end after
  any `account_suspended`. The proof is the web's refresh cookie (with the site's `Origin`) or
  exactly one of the app's refresh token, the e-mail and password, or a Google ID token
  (`SuspensionProof`). It never issues tokens or starts, rotates or revokes a session (an old
  refresh token is `401` without reuse revocation); it shares `RefreshPerIp`, `LoginPerIp` +
  `LoginFailuresPerEmail` (with login's dummy hash and answers) and `GooglePerIp`. `404` when the
  account is not suspended now or not verified. Who suspended it and from where stay staff-only.
- `Me.password_changed_at` (BG-ID-05, W-ACCOUNT-01): when the password was last set, the
  `identity.users.password_changed_at` column. Written in the same statement as the hash by
  `users::insert` (register), `set_password_hash` (change and reset) and `set_demo_password_hash`
  (staging demo); never by `replace_password_hash` (the login rehash: the password did not change).
  `null` for an account without a password and for passwords set before 2026-12 (no backfill: no
  record tells when they were set).
- `Me.country` (FR-05.10, #75): ISO 3166-1 alpha-2, `TR` for every new account, also in
  `TokenResponse.user`. Changed only with `PATCH /api/users/me/country` (`{ "country": "DE" }`
  → `200 Me`; `422` for anything but `SUPPORTED_COUNTRIES` in `domain.rs`: DE, ES, FR, GB, IT, NL, TR, US; no rate limit). Register and Google
  sign-up take no country. Clients pass it to catalog (`GET /api/films/{id}?country=`);
  catalog never asks identity.
- `AccountDeletionStep` + `AfterCommit` (ADR 0023): an area whose rule a foreign key cannot
  express (chat's room hand-over) implements the trait and is registered in
  `services/api/src/state.rs` with `IdentityService::with_deletion_step(Arc::new(step))`.
  `before_delete(conn, user)` runs inside the deletion's transaction, after the user row lock
  and the confirmation, before the `users` row goes; it writes only its own schema and returns
  frames and events as `AfterCommit::new(async move { … })` (or `AfterCommit::nothing()`),
  which runs only after the commit, in a task of its own, so a dropped request cannot skip it
  (SEC-CHAT-14). An error rolls the whole deletion back (`500`; only the
  step's name is logged). A step must not hold `IdentityService` (reference cycle). Test it
  with `test_service(db).0.with_deletion_step(...)`.
- `AdminService` (admin-api, T-04; spec §29): `new(identity, verification)`, built in
  `state.rs` as `AppState::admin` and served by `admin_router` (`/api/admin/users`, `…/{id}`,
  `…/{id}/role`, `…/{id}/suspension`, `…/{id}/history`, `/api/admin/statistics`). Use cases:
  `users(actor, UserQuery)`, `user`, `change_role(actor, user, role, Confirmation)` (→ `RoleChange`;
  the acting Admin's password or fresh Google token as for deletion, wrong ones counted with it
  through `confirm_credential` (ADR 0038); E-06
  to every Admin and the user after commit; ADR 0037), `suspend`,
  `lift_suspension(actor, user, reason)` (reason required, stored as `lift_reason`), `history(actor, user, page)`, `statistics`; Admin only, `retain_recent`
  from the hourly job. `IdentityService::suspend` stays the moderation queue's door
  (`origin = moderation_queue`); the panel records `admin_panel`.
- `StatsSource` + `PlatformCount` (ADR 0026): each area that owns a count of the admin
  statistics implements it with a pool-only struct (`profile::ProfileCounts`,
  `chat::ChatCounts`, `screenings::ScreeningsCounts`, `moderation::ModerationCounts`), registered
  with `AdminService::with_stats_source`. A count with no source or two sources is a `500`.
- `VerificationService` (T-03, `src/verification/`, design
  `docs/superpowers/specs/2026-11-16-identity-verified-accounts-design.md`): `apply`, `my_status`,
  and for admins `pending`, `application`, `approve`, `reject`, `revoke`; `is_verified(&[UserId])`
  for the blue tick and public rooms (no actor: the tick is public), and
  `VerificationService::is_verified_on(conn, &[UserId])`, the same answer on the caller's
  connection, for an area holding a transaction or row lock (chat's room heir, SR-42);
  `account_types(&[UserId])`,
  the type of each verified user among them (same rule as `is_verified`, public, BG-SOC-01). `pending_count(actor)`:
  the pending applications in all, for Admins (`total` of the pending list, BG-STAFF-01).
  `with_profile_cards(Arc<dyn ProfileCards>)` (bound in `state.rs`): the Admin's answers carry
  the applicant's `display_name` and `photo_version`, looked up as that Admin (no staff bypass;
  unbound: `null`; BG-STAFF-02). Built in `state.rs` as
  `AppState::verification`.
- Verification routes (`src/http/verification.rs`, `verification_router`, mounted by
  `services/api`): `POST /api/verification/applications` and `GET /api/verification/me` (without
  the applicant id and the deciding admin); for admins the pending list, one application,
  approve, reject and `POST /api/admin/users/{id}/revoke-verification`. Tests:
  `services/api/tests/verification_http.rs`.
- `LinkCheck` (port): application links also meet moderation's blocked domains; `moderation`
  implements it, `state.rs` sets it with `VerificationService::with_link_check` (SEC-VER-02).

## Rate limits in other crates

Every crate that depends on identity uses its limiter instead of writing one (spec §11.5,
ADR 0021). Example for #66's `apply`:

```rust
use identity::{ClientIp, KeyedLimit, Quota};

// In the service, built once (cheap to clone):
apply_limit: KeyedLimit::new("verification_apply_per_user", Quota::per_day(3)),

// At the start of the use case, before any other work:
self.apply_limit.check(&actor.id.to_string())?;   // AppError::RateLimited → 429 + Retry-After
```

- Key by `actor.id` for logged-in routes; by `ClientIp` (an extractor that works with any router
  state) for anonymous ones, always through `ClientIp::limit_key()` / `ip_limit_key(ip)` (an
  IPv6 client counts as its /64, as the global budget does; SR-35), never `ip.to_string()`.
  Never read `X-Forwarded-For` or `X-Real-IP` yourself.
- Rules where only failures count: `check(key)` before the attempt, `refund(key)` after a
  success. Key a failure budget a logged-in user can hit by the session (`actor.session`), with a
  ceiling per user, never by the user alone: a session someone else holds must not be able to
  lock the owner out (SR-01, ADR 0038). `peek(key)` checks without counting, but peek-then-check overshoots under concurrency.
- Call `retain_recent()` on each of your limits from your crate's hourly job.
- Put the numbers in your spec; the requirement is FR-02.9 / NFR-10. A refusal is logged with the
  limit's name only, never the key.

## Rules for this area

- **Test-first, visible in history** (Project Plan Maintainability NFR, R-03, R-12, WBS-17.1):
  every behaviour change starts with failing tests, committed alone as `test(identity): …`
  before the `feat`/`fix` commit that makes them pass. Note the red result (the failing tests
  and why they failed) in the part merge and in the PR. A test that strengthens an existing one
  shows its red by breaking the code on purpose. Docs-only changes are exempt.
- `AccessPolicy` is the single implementation of block, privacy and suspension rules. Other crates call it; they never re-implement or cache it.
- Hidden resources return `AppError::NotFound` so a blocked user cannot tell they are blocked.
- No endpoint may reveal whether an e-mail has an account: register, resend and forgot answer
  `202` either way; login burns a dummy argon2 hash for unknown e-mails.
- Passwords: 10–128 chars, `zxcvbn` score ≥ 3, argon2id (crate defaults) inside `spawn_blocking`.
- Access token: JWT HS256, 15 min, no role inside; every resolution checks session, suspension
  and role in one query. Refresh token: random, SHA-256 stored, rotated on every use, any reuse
  revokes the session; 30 days sliding, 90 days absolute.
- E-mail verification is mandatory before login; there is no bypass flag in any environment.
  Verifying needs the link's token **and the account's password** (`verify_email(VerifyEmailInput)`,
  login's `LoginPerIp` + `LoginFailuresPerEmail`; wrong `401`, the link stays usable);
  `check_verify_link` (`POST /api/auth/verify-email/check`) gives only the username and creation
  time for the page, without verifying (ADR 0037, SR-04).
- Account deletion deletes the `users` row (ADR 0020). Every FK to `users` is `ON DELETE CASCADE`
  and indexed, except columns recording what a user did to someone else (`*_by`): those are
  `SET NULL` with a `*_by_name` snapshot. The deletion stores a tombstone of keyed hashes of the
  e-mail and username (`tombstone.rs`, ADR 0036): for 30 days register, Google sign-up, the
  username check, a username change and a Google sign-up's generated name treat them as taken; a
  new path that takes an e-mail or username checks `store::tombstones` too. An Admin cannot delete
  their account. Registered
  deletion steps of other areas run in the same transaction, before the delete (ADR 0023).
- No route grants Admin except an Admin's role change; the first Admin comes from `grant_admin`.
  Every role change is confirmed like account deletion (`Confirmation`, `confirm_credential`)
  and mails E-06 to every Admin and the user (ADR 0037).
- A password typed to confirm something while logged in (password change, deletion, role change)
  is counted by `count_confirmation` (`confirm_credential` does it): 5 failures per 15 minutes
  per session for the three together, 50 an hour per user, given back when right (ADR 0038). A
  new confirmation uses it too.
- Every session revocation publishes `SessionsRevoked { user, sessions }` after commit.
- Every path that turns a credential into an `Actor` or new tokens (resolver, refresh, ws ticket,
  hand-off code) uses `service::resolver::session_access`: session alive, e-mail verified, not
  suspended. Do not add a second copy of these checks.
- Every session records its client (`sessions.client`, `SessionClient`): `mobile` when the
  tokens go out in the body (`X-Client: mobile`), else `web`. A new way to start a session passes
  the transport its refresh token uses to `start_session`. Only a `mobile` session may issue a
  web hand-off code; any other gets `NotFound` before the limit counts (SEC-ID-05,
  authz-hardening). `login(input)` makes a web session; the HTTP route calls `login_from(client,
input)`. Google sign-in is the same: `google_sign_in(input)` is web, and `POST
/api/auth/google` calls `google_sign_in_from(client, input)`, so a Google sign-in in the app
  can issue hand-off codes too.
- A redeemed hand-off code's web session records the issuing app session as `sessions.parent_id`
  (ADR 0036): `sessions::revoke` revokes a session with its children, and `session_access` ends a
  child whose parent is revoked, expired or gone. A new path that revokes one session uses
  `sessions::revoke` and publishes every id it returns.
- Lock order in transactions: user row → sessions → tokens (account deletion's cascade order).
  A new session goes through `start_session` with a `SessionProof`, which locks the user row
  `FOR SHARE` and re-checks the proof, so a concurrent reset, password change or logout-all
  cannot miss it. `FOR KEY SHARE` alone does not conflict with `UPDATE users`.
- Reset links (forgot) and verification links: 32 random bytes in the URL fragment, SHA-256
  stored, single use; a new link invalidates the older ones of its kind. Limits: forgot 3/hour
  per e-mail and 10/hour per IP (silent `202`), reset 30/minute per IP (spec §12, §22).
- Rate-limit every auth route through `RateLimiter` (limits in the spec, section 12); the client
  IP comes only from `ClientIp` (never read `X-Forwarded-For`).
- Never log passwords, tokens, refresh cookies, reset/verification links or auth request bodies,
  including the password-strength preview's and the suspension notice's bodies (BG-ID-02,
  BG-ID-04).
- Google (auth-google, spec §8.3 and §27): ID tokens are checked by `GoogleVerifier`
  (`src/google.rs`) against Google's JWKS behind the `GoogleKeys` trait (`HttpGoogleKeys` in
  production; tests sign their own tokens with `testing::GoogleTestKeys` and build the service
  with `testing::google_test_service`). Auto-link only to a **verified** account, and only when
  Google is authoritative for the address (`GoogleIdentity::email_authoritative`: gmail.com or a
  matching `hd`). Link asks for no password (ADR 0027); every new link and every auto-link
  sends the notice mail E-05 (`mail::google_linked_mail`, "Google was connected to your Solaris
  account") after commit, never for a new Google account, a repeated or a refused link. A bad Google
  token is `401` on `POST /auth/google` but `422` on the Bearer routes (link, deletion
  confirmation), so clients never end the session over it. Unlink needs a password. The way
  back from a link the owner did not make (ADR 0038, SR-01): unlink ends every other session in
  its transaction (`store::sessions::revoke_others` keeps the caller and its hand-off parent) and
  has no rate limit; a password reset deletes the link with the sessions; link and unlink check
  the caller's session again under the user row lock (`session_access`). Link attempts count per
  session (`GoogleLinkPerSession`), only a new link per user (`GoogleNewLinkPerUser`). A
  Google-only account confirms deletion with a fresh (≤ 10 min) ID token of its own Google
  account (`testing::google_only_confirmation` gives one in other crates' tests). The client
  secret is never used. `GOOGLE_CLIENT_IDS` unset: Google routes `404`, startup warning.
- Every security measure has a test and a row in `docs/security.md` (new rows: `SEC-ID-nn`);
  update it in the same PR.
- Test the policy as a table: block × privacy level × match × role (risk R-03).
- Admin and moderator routes live in their own router with the role check at the top.
