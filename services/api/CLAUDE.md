# `services/api`

The backend program. It contains **wiring, not business logic**: everything an area does lives
in its crate. Adapters between crates of the same layer are allowed (ADR 0017): they only map
types and forward the call, with no rules of their own.

## Files

- `src/main.rs`: config, the schema (`schema::prepare`), connection pool, moderation's stored word lists
  (`load_filter`), server, graceful shutdown.
- `src/config.rs`: environment variables, read with `Config::from_vars` (tests pass a map):
  `DATABASE_URL`, `API_PORT` (= 3000), `JWT_SECRET` (≥ 32 bytes), `PUBLIC_BASE_URL`, `SMTP_URL`,
  `MAIL_FROM` (bare address), `TRUSTED_PROXIES`, `GOOGLE_CLIENT_IDS` (auth-google);
  `API_RATE_LIMIT_PER_MINUTE`, `API_MAX_BODY_BYTES`, `API_REQUEST_TIMEOUT_SECS` (optional,
  `limits.rs`; an empty value keeps the default);
  `TMDB_ACCESS_TOKEN`, secret, read by the catalog jobs and by `main.rs` for the film and
  person pages; optional for the server: without it those pages show only stored details;
  `S3_ENDPOINT`, `S3_REGION`, `S3_BUCKET`, `S3_ACCESS_KEY_ID`, `S3_SECRET_ACCESS_KEY` (the
  profile photo bucket, `Config::photo_store`: all five, no defaults; none set keeps photos in
  memory, allowed only when `PUBLIC_BASE_URL` is on localhost). `database_options` builds the
  connection: use it (or `database_from_env` in a command), never `.connect(url)`, so a remote
  database must show a valid certificate (SEC-OPS-01). Dev values in
  `.devcontainer/compose.yaml`. List and rules: identity auth spec, section 14.
- `src/state.rs`: `AppState::new(db, identity_config, mailer)` builds every service in
  dependency order (tests: `identity::testing::test_config()` and `MemoryMailer`);
  `AppState::with_photo_store(.., Option<S3Settings>)` (what `main.rs` calls) also puts profile
  photos in the S3 bucket (`tests/photo_store.rs`). This is the
  only place areas are connected: pass a service or a trait implementation (e.g. `recommender`
  as `identity::RelationshipLookup`) into the constructor of the crate that needs it.
  It also builds the one `realtime::Hub` (`state.realtime`), shares it and the recommender
  (matches, for private conversations) with `chat`, and
  registers chat's `MessageSource` and `RoomSource` and screenings' `MovieNightSource` and
  `FilmEventSource` (over `chat::RoomAccess`) with moderation, and chat's and moderation's `AccountDeletion`
  with identity (`with_deletion_step`, ADR 0023; every clone of `IdentityService`, such as
  moderation's, runs it). It binds `recommender.match_lookup()` into identity
  (`bind_relationships`) for the `matches_only` privacy level; `tests/match_privacy.rs` checks
  it. It builds `AppState::admin` (`identity::AdminService`) with every area's statistics
  source (`with_stats_source`, ADR 0026; `tests/admin_stats_http.rs`); `lib.rs` mounts
  `identity::admin_router`. A port, source or step
  registered after construction must not hold a service that holds the registry (a cycle
  keeps the state alive; `tests/state_drop.rs`, dev log 2026-11-22).
- `src/adapters.rs`: ports of one crate implemented with the service of another crate in the
  same layer (ADR 0017). Today: `ModerationTextScreen` (`profile::TextScreen` over
  `ModerationService`), `ModerationFilmScreen` (`catalog::FilmTextScreen` over
  `moderation::TextCheck`, not the service: a reference cycle, `tests/state_drop.rs`) and `ProfileAboutSource` / `ProfileReviewSource` / `ProfileListSource` (moderation's
  `ContentSource` for profiles, reviews and lists over `profile::AboutSource` / `ReviewSource` /
  `ListSource`, `restore` included, SR-19), and `MetInChatOrMatches` (moderation's `Encounters` over chat's `SharedRooms` and
  recommender's `MatchLookup`, pool-only, SR-20). Each adapter has a test in `tests/adapters.rs`.
- `src/lib.rs`: `app()` merges `routes::router()` (system routes), `openapi::router()` and every
  area crate's `router()` under `/api`, plus `/ws` outside it; an unknown `/api` path answers
  `404 not_found` in the error contract. `limits::apply` wraps `/api` and `/ws` together, and the
  `TrustedProxies` extension is added outside it, so both key by the visitor behind Caddy (a
  layer on the `/api` router alone never reaches `/ws`). `MIGRATOR` embeds `db/migrations`.
  `api_pool()` is the running API's pool: PostgreSQL ends a query after `REQUEST_TIMEOUT`;
  `schema::prepare` uses a connection without that limit.
- `src/schema.rs` (ADR 0033, SEC-OPS-02): a program that starts calls `schema::prepare`: it migrates a
  local database and only checks any other. On a server the API's role can read and write rows, no
  more, so never call `MIGRATOR.run` or change the schema from the API or an operator command.
  `src/bin/migrate.rs` migrates a server (run by the deploy; `MIGRATION_DATABASE_URL`, never in the
  API's environment) and gives the API's role its rights. Tests: `tests/database_roles.rs`, which
  runs the SQL of `infra/deploy/database/`.
- `src/limits.rs` (ADR 0028): limits for every request, on top of the areas' own. A budget per
  client IP (1200 a minute, IPv6 per /64; identity's `KeyedLimit` + `ClientIp::limit_key`, the key of identity's per-IP rules too; `429`), a
  smaller one for `limits::SEARCH_ROUTES` (600 a minute),
  request bodies up to 64 KiB (`413 payload_too_large`, also for bodies sent without
  `Content-Length`; a route's own `DefaultBodyLimit` wins), 30 s per request (`REQUEST_TIMEOUT`,
  `503 timeout`), 120 s for the upload routes of `limits::UPLOAD_ROUTES` (the profile photo;
  `UPLOAD_TIMEOUT`, ADR 0030). It also adds `catalog::FetchClient` (the same key) to every
  request, catalog's share of on-demand TMDB fetches. `AppState.request_limits` holds the
  counters; `main.rs` sets the configured ones and forgets idle addresses every minute. Tests:
  `tests/request_limits.rs` (set a tight budget with `state.request_limits =
RequestLimits::new(..)`; `limits::apply` also wraps a test router).
- `src/ws.rs`: `GET /ws?ticket=…`, the WebSocket (close codes in `crates/realtime/CLAUDE.md`).
- `src/jobs.rs`: background tasks, started once from `main.rs` (`jobs::spawn`): forwards
  `state.events` to the crates that handle them (recommender; screenings for chat's room
  events) and runs the scheduled jobs (recommender twin recompute every 15 minutes,
  screenings' Movie Night steps every minute; moderation's linked content scan every five
  minutes; every hour, catalog's upcoming sync (runs once a day) and the release reminders of
  the day, and catalog's clean-up of film details (30 days without a view, or over the cap)). `close_ended_connections` is the hub's own event
  subscription and `notify_from_events` is notification's. `state.rs` gives catalog and
  verification the shared bus (`with_events`); `tests/catalog_events.rs` and
  `tests/verification_http.rs` check it.
- `src/openapi.rs`: merges every crate's `ApiDoc`; serves `/api/openapi.json` and `/api/docs`.
- `src/bin/openapi.rs`: prints the document for `yarn api:generate`.
- `src/bin/catalog_import.rs`: the one-off initial TMDB import, `yarn catalog:import` (needs
  `TMDB_ACCESS_TOKEN`). Its pool is `catalog_import_pool()` in `lib.rs`: the pool sizes are
  named constants there (`API_MAX_CONNECTIONS` 10, `CATALOG_IMPORT_MAX_CONNECTIONS` 4), and
  `tests/catalog_import_pool.rs` checks that both fit in Supabase's 15
  (`SESSION_POOLER_MAX_CONNECTIONS`). Change a pool's size only through them.
- `src/routes/`: system routes only (`/api/health`).
- `tests/`: HTTP tests with `tower::ServiceExt::oneshot` and `#[sqlx::test(migrator = "api::MIGRATOR")]`.

## Authentication wiring (auth-core; ADR 0013)

- `app()` adds `Extension(kernel::ActorResolverHandle(Arc::new(state.identity.clone())))` to the
  `/api` router; handlers then take `actor: Actor` / `Option<Actor>`.
- `main.rs` serves with `into_make_service_with_connect_info::<SocketAddr>()` so
  `identity::ClientIp` can see the peer address; `app()` adds `identity::TrustedProxies`
  (from `TRUSTED_PROXIES`) as an extension (ADR 0015).
- The request log (`TraceLayer`) records method and **path only**, never the query string
  (`/ws?ticket=…`); `tests/no_secrets_in_logs.rs` checks it (SEC-80).
- `main.rs` runs `identity::jobs::cleanup`, `moderation::jobs::hourly`,
  `screenings::jobs::hourly`, `verification.retain_recent()`, `AdminService::retain_recent`,
  `chat.retain_recent_limits()`, `ProfileService::retain_recent` (forget idle write-limit keys)
  and `notification.delete_older_than` every hour.
- `openapi.rs` registers the `bearer` security scheme; `tests/protected_routes.rs` calls every
  operation marked `security(("bearer" = []))` without a token and expects `401`.
- `/ws` (`src/ws.rs`): redeem the ticket through `state.identity` before the upgrade, hand over
  to `realtime` (`Hub::connect`), then call `state.identity.ensure_session_active(&actor)`
  (an error drops the connection; identity auth spec §8.4) and `state.chat.subscribe_rooms`.
  The pump activates the connection (`Connection::activate`) only once the socket is open, and
  gives a socket up when a send takes over 10 s.
- `src/bin/grant_admin.rs`: the operator's first-Admin command,
  `yarn admin:grant <email>` (ADR 0021).
- `src/bin/staging_demo_seed.rs` + `src/staging_demo.rs`: the staging demo accounts (WBS-17.4,
  SEC-OPS-11; `docs/deployment.md`, "Demo accounts"). Embeds the demo seed files; identity's
  part goes through `identity::Operator` (`admin_by_email`, `demo_password_hash`, `set_demo_passwords`).
  Tests: `tests/staging_demo.rs`.
- Event wiring: `SessionsRevoked` and `UserSuspended` → realtime hub disconnects
  (`jobs::close_ended_connections`); a lagged subscription drops every socket.
- `tests/ws.rs` starts a real server and starts only `close_ended_connections`, not
  `jobs::spawn`, and runs at most three servers at once: more parallel test pools starve the
  connections `#[sqlx::test]` shares (dev log 2026-11-28).

## Adding things

- New area route: write it in the crate's `http.rs`, list it in that crate's `ApiDoc`, then run
  `yarn api:generate`. Nothing changes here unless the crate's router is new.
- New background job: write the function in the crate's `jobs.rs`, schedule it here with a tokio
  interval task.
- New event handler: subscribe to `state.events` here and call the handling crate's service.
- New environment variable: add it to `config.rs` with a clear error when missing, and to the
  README / ADR that explains it. Never give secrets a default value.
- New route with a body that is not JSON (an upload): give it its own
  `DefaultBodyLimit::max(..)`, like the profile photo, or the 64 KiB cap of `limits.rs`
  refuses it, and add it to `limits::UPLOAD_ROUTES` for 120 s instead of 30 s (ADR 0030;
  `tests/upload_routes.rs` fails until you do). Timeouts are the named constants of
  `limits.rs`, never bare numbers in code or tests.
