# 0026. Admin statistics through an identity port that each area implements

- **Status:** Proposed (needs the owners' review in the admin-api PR)
- **Date:** 2026-12-03
- **Deciders:** @eemreyazc (identity, T-04); to be agreed by @cigdemahmet27 (profile), @tahacali
  (chat), @itu-itis23-ciftcia22 (screenings, moderation)

## Context

FR-04.7 asks for the number of users, logged films, reviews, rooms, Movie Nights, Film Events and
reports on the admin panel (UC-04.4). The admin API lives in `identity` (layer 1), but only users
are identity's: the other counts are rows in `profile`, `chat`, `screenings` and `moderation`
(layers 2–5). A crate may query only its own schema (ADR 0003, `check-schema-boundaries.sh`), and
identity may not depend on the higher crates. The identity spec left this open (§16 question 2):
(a) a route in `services/api` that calls every owning service, or (b) a port in identity that each
owning crate implements, wired in `services/api/src/state.rs`.

## Decision

Option (b).

- `identity` declares `StatsSource` (`async fn counts() -> Vec<(PlatformCount, u64)>`) and the
  closed list `PlatformCount { LoggedFilms, Reviews, Rooms, MovieNights, FilmEvents, Reports }`.
  Identity counts the users itself.
- Each owning crate adds one public struct that holds only the pool and implements the port with
  one count query on its own schema: `profile::ProfileCounts` (logged films, reviews),
  `chat::ChatCounts` (rooms), `screenings::ScreeningsCounts` (Movie Nights, Film Events),
  `moderation::ModerationCounts` (reports).
- `state.rs` registers them with `AdminService::with_stats_source`. `GET /api/admin/statistics`
  lives in identity's admin router with every other admin route.
- Every count must come from exactly one source. A missing or doubled count, or a failing source,
  fails the whole answer (`500`, logged): UC-04.4 E1 shows an error page, never partial numbers.
- What each count means (records that exist now): users = verified accounts; logged films = diary
  entries; reviews, Movie Nights and Film Events = rows moderation has not removed (cancelled and
  past nights and events included); rooms = open public and private rooms, not closed by their
  last member or by moderation (private conversations are not rooms); reports = users'
  reports, open and reviewed. Each owner may change their own count's rule in their crate.

## Consequences

- No new dependency between crates; the layer graph is unchanged. Each teammate's crate gains one
  small file, one store function and one export, with a test in `tests/counts.rs`.
- The admin role check, the route, the contract and the error rule stay in one place (identity),
  and `services/api` stays wiring only (its `CLAUDE.md`).
- A new count means a new `PlatformCount` variant (identity), a source in the owning crate and a
  field in `PlatformStatistics`. Forgetting to register the source fails the identity and HTTP
  tests (`admin_stats.rs`, `admin_stats_http.rs`), not production silently.
- The sources hold only the pool, so they cannot form a reference cycle with identity
  (`tests/state_drop.rs`), and each count is one indexed or small `count(*)`; no caching.

## Alternatives considered

- **(a) A route in `services/api` calling each service.** It needs no port, but it adds a route
  with a role check and business meaning ("what counts as a review") to the wiring crate, and a
  public count method on every service anyway. It would also split the admin API between two
  routers and two `ApiDoc`s.
- **Cross-schema SQL from identity** (one query over every schema): fastest, but it breaks data
  ownership (ADR 0003) and the CI boundary check.
- **Events that keep counters in identity:** eventual, needs handlers and back-fill in every area,
  and drifts when an event is missed; far more code for seven numbers an Admin reloads by hand.
