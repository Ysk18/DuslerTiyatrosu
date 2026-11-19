# 0003. Modular monolith: one crate per area

- **Status:** Accepted, extended by [0017](0017-same-layer-ports.md) (crates of the same layer)
- **Date:** 2026-11-05
- **Deciders:** team

## Context

The Project Plan splits the product into areas with one owner each (T-01 … T-15). We compared
splitting them into microservices with separate repositories against keeping one program. The
microservice version needed 8 services, 15 repositories, a gateway, a message broker and a
database per service; estimated with the plan's own scale it adds about 9.9 man-weeks of
infrastructure work, against a 1.9 man-week buffer. Several plan rules also need data from
several areas at once (blocking everywhere, "matches only" privacy, yearly statistics, user
suspension).

## Decision

One backend program (`services/api`) built from one crate per area: `identity`, `catalog`,
`profile`, `moderation`, `recommender`, `notification`, `chat`, `screenings`, plus `kernel`
(shared types) and `realtime` (WebSocket hub). Rules:

1. Layers; a crate depends only on lower layers (enforced by Cargo, no cycles).
2. Same internal layout everywhere: `domain` / `store` / `service` / `http`.
3. One PostgreSQL schema per area; a crate queries only its own schema (CI check).
4. Cross-area calls are function calls; upward needs use traits wired in `services/api`;
   events only for side effects.
5. Security rules are checked synchronously through `identity`.

Details: `docs/architecture.md`.

## Consequences

- Areas have clear boundaries and owners without network calls, distributed transactions or
  extra deploys.
- One transaction can cover several areas; one log stream; one deploy.
- No independent scaling of areas (not needed here). If it ever is, a crate can be moved into
  its own program behind the same service interface.
- Discipline is partly by convention (schema boundaries are checked by a script, not by the
  database).

## Alternatives considered

- **Microservices with separate repositories:** see context; rejected for cost and consistency
  problems.
- **One crate with modules:** simpler, but nothing stops modules from reaching into each other;
  separate crates make the compiler enforce the boundaries.
