# 0002. Backend in Rust with Axum and sqlx

- **Status:** Accepted (replaces the NestJS backend in the first charter draft)
- **Date:** 2026-10-17
- **Deciders:** team

## Context

The first charter draft had a NestJS API plus Rust for the recommender and the spam filter.
Two backend languages would double tooling, CI and knowledge needed to review each other.

## Decision

The whole backend is Rust: Axum (HTTP, WebSocket), tokio, sqlx (PostgreSQL, compile-time
embedded migrations), utoipa (OpenAPI). The recommender and moderation filter are Rust crates
inside the same program.

## Consequences

- One language and toolchain for every backend task; clippy and tests in CI catch a lot early.
- Nobody has used Rust before: the plan adds a 25% learning overhead to every Rust estimate
  (R-09). Keep code simple, follow the crate layout, and use AI assistants for compiler errors.

## Alternatives considered

- **NestJS + Rust services:** faster start for TypeScript developers, but two stacks and a
  network boundary between them.
- **Python for the recommender:** easier experimentation, but a third language and the charter's
  "custom linear algebra in Rust" commitment.
