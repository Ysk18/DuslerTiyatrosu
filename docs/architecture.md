# Architecture

Solaris has one Rust backend program (`services/api`) built from one crate per area of the
Project Plan, a React web app, a Flutter mobile app and one PostgreSQL database (Supabase in
production). This document describes how the pieces fit together. Why it is built this way:
`docs/decisions/0003-modular-monolith.md`.

## 1. Runtime view

```
 Browser ──┐                       ┌──────────────── services/api (one process) ───────────────┐
           ├─▶ Caddy :8080 ─ /api ─▶│ routes of every area crate  ·  /api/docs  ·  /ws           │
 Flutter ──┘        │               │ AppState: identity, catalog, profile, moderation,          │
                    └── / ─▶ web    │           recommender, notification, chat, screenings      │
                                    │ EventBus (in-process)  ·  realtime hub  ·  scheduled jobs  │
                                    └───────────────┬──────────────────────────┬──────────────────┘
                                                    │ sqlx                     │ S3 API
                                             PostgreSQL 17              object storage
                                       (local container / Supabase)  (Supabase Storage)
```

Locally everything runs in the dev container; Caddy is the single entry point
(http://localhost:8080). In production the same Caddy + API + web run on one VM, the database
and storage are Supabase.

## 2. Crates and layers

A crate may depend only on crates in lower layers. Each crate's `Cargo.toml` already lists the
crates it may use, so a reverse dependency creates a cycle and the workspace stops compiling.

| Layer | Crate          | Plan                                                              | May depend on                                    |
| ----- | -------------- | ----------------------------------------------------------------- | ------------------------------------------------ |
| 5     | `screenings`   | T-13 Movie Nights, T-14 Film Events                               | identity, catalog, moderation, recommender, chat |
| 4     | `chat`         | T-11 Chat Rooms & Private Messages                                | identity, moderation, recommender, realtime      |
| 3     | `recommender`  | T-09 Taste Matching, T-10 Recommendations                         | identity, catalog, profile                       |
| 3     | `notification` | T-12 Notifications                                                | identity, realtime                               |
| 2     | `profile`      | T-07 Cinema Profile, T-08 Watch Diary                             | identity, catalog                                |
| 2     | `moderation`   | T-15 Content Moderation                                           | identity                                         |
| 1     | `identity`     | T-01 Auth, T-02 Authorization, T-03 Verified Accounts, T-04 Admin | —                                                |
| 1     | `catalog`      | T-05 Film Database, T-06 Upcoming Releases                        | —                                                |
| 1     | `realtime`     | WBS-16.6 WebSocket base                                           | —                                                |
| 0     | `kernel`       | shared types                                                      | —                                                |

Every crate depends on `kernel`. `services/api` depends on all of them and wires them. When two
crates of the same layer need each other, the crate that needs the answer declares a port (a
trait) and `services/api/src/adapters.rs` implements it with the other crate's service. An
adapter only maps types and forwards the call (ADR 0017).

## 3. Inside an area crate

```
crates/<area>/
  CLAUDE.md      owner, schema, rules of the area
  src/lib.rs     public surface: <Area>Service, DTOs, router(), ApiDoc
  src/domain.rs  pure rules (no database, HTTP or async), unit tested
  src/store.rs   SQL on the area's own schema
  src/service.rs use cases: transactions, permission checks, calls to other crates, events
  src/http.rs    axum handlers, input validation, DTOs (ToSchema), ApiDoc
  src/jobs.rs    scheduled work, if any
  tests/         #[sqlx::test] integration tests
```

`domain` and `store` are private: other crates can reach an area's data only through its
service.

## 4. Data ownership

- One database, one schema per area crate: `identity`, `catalog`, `profile`, `moderation`,
  `recommender`, `notification`, `chat`, `screenings`. Nothing in `public`.
- A crate queries only its own schema. Cross-area data comes from the owning service
  (`catalog::CatalogService::summaries(&ids)` instead of a join into `catalog`). CI runs
  `scripts/check-schema-boundaries.sh` on every PR.
- Foreign keys across areas only to `identity.users(id)` and `catalog.films(id)`; other
  cross-area references are stored as ids.
- Because it is one database, a request touching several areas can use one transaction; services
  offer variants that take `&mut Transaction` where that is needed.
- Migrations: one ordered folder `db/migrations`, file names carry the area
  (`<timestamp>_<area>_<description>.sql`). See `db/CLAUDE.md`.

## 5. Communication between areas

| Mechanism                | Use when                                        | Example                                                                                                                     |
| ------------------------ | ----------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------- |
| Direct call (downward)   | the answer is needed now; all security checks   | `chat` → `identity` block check, `profile` → `catalog::summaries`                                                           |
| Trait inversion (upward) | a lower crate needs an answer from a higher one | `identity::RelationshipLookup`, implemented by `recommender`; `identity::StatsSource`, implemented by four areas (ADR 0026) |
| `kernel::EventBus` event | something happened and others react later       | `RatingLogged` → `recommender` marks the user for recompute                                                                 |

Events are published after the transaction commits. Handlers are idempotent. An event lost on
restart is caught up by the next scheduled job; if that is ever not good enough, the same
`DomainEvent` enum moves to an outbox table.

| Event                                                       | Publisher                    | Listeners                                                                                                               |
| ----------------------------------------------------------- | ---------------------------- | ----------------------------------------------------------------------------------------------------------------------- |
| `UserBlocked`                                               | identity                     | chat (open shared rooms read again, SEC-CHAT-16), recommender (cleanup only); notification filters blocks on every read |
| `UserSuspended`                                             | identity                     | realtime (disconnect), chat, screenings                                                                                 |
| `SessionsRevoked`                                           | identity                     | realtime (disconnect those sessions' sockets)                                                                           |
| `RatingLogged`                                              | profile                      | recommender                                                                                                             |
| `MatchRequested`, `MatchApproved`                           | recommender                  | notification                                                                                                            |
| `MessageSent`                                               | chat                         | none yet                                                                                                                |
| `DirectMessageSent` (a private message, with its recipient) | chat                         | notification                                                                                                            |
| `RoomModeratorAppointed`, `RoomMemberRemoved`               | chat                         | notification                                                                                                            |
| `SpoilerMarked`, `SpoilerMarkRemoved`                       | chat                         | notification (the author's notice; removal deletes it if unread)                                                        |
| `RoomMemberLeft`, `RoomClosed`                              | chat                         | screenings, notification (hide the room's notices)                                                                      |
| `ScreeningNotice` (recipients in the event, screenings J2)  | screenings                   | notification                                                                                                            |
| `MovieNightCreated`                                         | none (unused, screenings J2) | none                                                                                                                    |
| `ReleaseUpcoming`                                           | catalog (job)                | notification (a release reminder to each watcher, FR-06.7)                                                              |
| `ContentRemoved`                                            | moderation                   | notification (the author's notice; hiding is a direct call)                                                             |
| `ReportsReviewed`                                           | moderation                   | notification (a `report_reviewed` notice to each reporter, FR-15.8)                                                     |

## 6. Security

- Authentication and sessions: `identity` (argon2id passwords, mandatory e-mail verification,
  15-minute JWT access tokens, strictly rotating refresh tokens, Google sign-in; passkeys are not built, ADR 0032). The
  kernel `Actor` extractor resolves the token lazily through `identity` (ADR 0013); WebSocket
  clients authenticate with a single-use ticket. Design:
  `docs/superpowers/specs/2026-11-07-identity-auth-design.md`.
- Authorization: `actor.require(Role::Moderator)` for role checks; `identity::AccessPolicy`
  for blocking, privacy levels (public / matches only / private) and suspension. Every area
  calls it synchronously before returning another user's data. Events never carry security
  decisions.
- Hidden resources answer `404 not_found`, so a blocked user cannot detect the block.
- Privacy is per section (`Scope`: profile, diary, reviews, lists, stats); the stricter of the
  section and the profile level applies.
- Rate limiting on auth and write-heavy routes, keyed by client IP (trusted from Caddy only) and
  account (ADR 0015); OWASP Top 10 checklist per feature (R-03). Every measure is listed in
  `docs/security.md`.

## 7. Realtime and jobs

- One WebSocket per client at `/ws`; `realtime::Hub` routes `Envelope { type, data }` frames to
  `Topic::User(id)` or `Topic::Room(id)`. Data is stored before it is published, so a client
  that missed a frame reloads over REST.
- Scheduled jobs are functions in each crate's `jobs.rs`, started by `services/api` as tokio
  interval tasks: TMDB sync (nightly), release reminders (daily), recommender recompute
  (15 min), Movie Night start (1 min), link checks (5 min), token and unverified-account cleanup (hourly).

## 8. API contract and clients

```
crates/*/src/http.rs   #[utoipa::path] handlers, #[derive(ToSchema)] DTOs, ApiDoc
        │
services/api           merges all ApiDocs → /api/openapi.json, Swagger UI at /api/docs
        │  yarn api:generate
        ▼
contracts/openapi.json ──▶ packages/api-types (openapi-typescript) ──▶ apps/web
                       └─▶ Dart client (when Flutter is scaffolded) ──▶ apps/mobile
```

CI regenerates the contract and fails if `contracts/` or `packages/api-types/` differ from what
is committed.

## 9. Tests

| Level            | Where                                            | Tool                                                                   |
| ---------------- | ------------------------------------------------ | ---------------------------------------------------------------------- |
| Pure rules       | `crates/*/src/domain.rs`                         | `cargo test`                                                           |
| Area use cases   | `crates/*/tests/`                                | `#[sqlx::test]` (fresh database per test)                              |
| Security rules   | `crates/identity/tests/`                         | table of block × privacy × match × role                                |
| HTTP             | `services/api/tests/`                            | `tower::ServiceExt::oneshot`                                           |
| Contract         | CI                                               | contract and types regenerated and compared                            |
| Web unit         | `apps/web/src/**/*.test.ts(x)`, next to the code | Vitest + jsdom + Testing Library (ADR 0018)                            |
| Acceptance (E2E) | `tests/acceptance/projects/solaris/`             | Cucumber + Selenium (web) + Appium (Android, iOS) (ADR 0024), WBS-17.2 |

## 10. Growing later

If one area ever needs to scale or deploy on its own (for example the recommender's
computation), its crate and schema can move into a separate program: the service type gets an
HTTP client implementation and nothing else in the callers changes. Until then, one process
keeps transactions, debugging and deployment simple.
