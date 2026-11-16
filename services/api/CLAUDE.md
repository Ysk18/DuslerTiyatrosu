# `services/api`

The backend program. It contains **wiring, not business logic**: everything an area does lives
in its crate. Adapters between crates of the same layer are allowed (ADR 0017): they only map
types and forward the call, with no rules of their own.

## Files

- `src/main.rs`: config, connection pool, migrations on startup, server, graceful shutdown.
- `src/config.rs`: environment variables (`DATABASE_URL`, `API_PORT` = 3000; `TMDB_API_KEY`,
  secret, read only by the catalog jobs). Planned
  (auth-core): `JWT_SECRET`, `PUBLIC_BASE_URL`, `SMTP_URL`, `MAIL_FROM`, `TRUSTED_PROXIES`;
  `GOOGLE_CLIENT_IDS` (auth-google). List and rules: identity auth spec, section 14.
- `src/state.rs`: `AppState::new(db)` builds every service in dependency order. This is the
  only place areas are connected: pass a service or a trait implementation (e.g. `recommender`
  as `identity::RelationshipLookup`) into the constructor of the crate that needs it.
  It also builds the one `realtime::Hub` (`state.realtime`), shares it with `chat`, and
  registers chat's `MessageSource` and `RoomSource` with moderation.
- `src/adapters.rs`: ports of one crate implemented with the service of another crate in the
  same layer (ADR 0017). Today: `ModerationTextScreen` (`profile::TextScreen` over
  `ModerationService`). Each adapter has a test in `tests/adapters.rs`.
- `src/lib.rs`: `app()` merges `routes::router()` (system routes), `openapi::router()` and every
  area crate's `router()` under `/api`; `MIGRATOR` embeds `db/migrations`.
- `src/openapi.rs`: merges every crate's `ApiDoc`; serves `/api/openapi.json` and `/api/docs`.
- `src/bin/openapi.rs`: prints the document for `yarn api:generate`.
- `src/bin/catalog_import.rs`: the one-off initial TMDB import, `yarn catalog:import` (needs
  `TMDB_API_KEY`).
- `src/routes/`: system routes only (`/api/health`).
- `tests/`: HTTP tests with `tower::ServiceExt::oneshot` and `#[sqlx::test(migrator = "api::MIGRATOR")]`.

## Authentication wiring (planned, auth-core; ADR 0013)

- `app()` adds `Extension(kernel::ActorResolverHandle(Arc::new(state.identity.clone())))` to the
  `/api` router; handlers then take `actor: Actor` / `Option<Actor>`.
- `main.rs` serves with `into_make_service_with_connect_info::<SocketAddr>()` so
  `identity::ClientIp` can see the peer address (ADR 0015).
- `openapi.rs` registers the `bearer` security scheme; `tests/protected_routes.rs` calls every
  operation marked `security(("bearer" = []))` without a token and expects `401`.
- `/ws` lives here: redeem the ticket through `state.identity`, then hand over to `realtime`.
- Event wiring: `SessionsRevoked` and `UserSuspended` → realtime hub disconnects.

## Adding things

- New area route: write it in the crate's `http.rs`, list it in that crate's `ApiDoc`, then run
  `yarn api:generate`. Nothing changes here unless the crate's router is new.
- New background job: write the function in the crate's `jobs.rs`, schedule it here with a tokio
  interval task.
- New event handler: subscribe to `state.events` here and call the handling crate's service.
- New environment variable: add it to `config.rs` with a clear error when missing, and to the
  README / ADR that explains it. Never give secrets a default value.
