# 0005. OpenAPI as the API contract

- **Status:** Accepted (replaces ts-rs type export)
- **Date:** 2026-11-06
- **Deciders:** team

## Context

The web app (TypeScript) and the mobile app (Dart) must use exactly the types the Rust API
sends. The plan also asks for API documentation (WBS-18.5). The first setup exported TypeScript
types with ts-rs, which cannot produce Dart or documentation.

## Decision

- Handlers carry `#[utoipa::path]`, DTOs derive `utoipa::ToSchema`; each area crate lists them in
  its `ApiDoc`, and `services/api/src/openapi.rs` merges them.
- The API serves `/api/openapi.json` and a Swagger UI at `/api/docs`.
- `yarn api:generate` writes `contracts/openapi.json` (committed) and generates
  `packages/api-types/src/schema.ts` with openapi-typescript. The Dart client will be generated
  from the same file.
- CI regenerates both and fails when they differ from the commit; a Rust test also compares the
  committed contract with the code.

## Consequences

- One source of truth (the Rust types), documentation for free, clients in any language.
- Every new route must be added to its crate's `ApiDoc`, otherwise it is missing from the
  contract.

## Alternatives considered

- **ts-rs only:** no Dart, no docs.
- **Hand-written OpenAPI first:** the contract and the code can drift apart.
