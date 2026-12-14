# 2026-11-06: Aligning the repository with the Project Plan

After the Project Plan (v1.0) changed several charter-era choices, `develop` was brought in line
with it. PRs #16–#20.

## What changed

- **Mobile:** Expo scaffold removed; `apps/mobile` waits for the Flutter shell (WBS-16.4). Web
  dropped the Expo-driven pins (React 19.3, ESLint 10) (#16).
- **PostgreSQL 17** locally and in CI, the same major as Supabase; the volume was renamed to
  `postgres17-data` because a new major cannot read old data (#17).
- **Modular monolith:** one crate per plan area with a shared `domain/store/service/http`
  layout, `kernel` and `realtime` crates, one schema per area, a CI check for schema boundaries
  (#18). Analysis that led here: microservices + 15 repositories would add ~9.9 man-weeks.
- **OpenAPI contract** with utoipa, `/api/docs`, `contracts/openapi.json`, TypeScript types via
  openapi-typescript; ts-rs removed (#19).
- **Documentation for people and Claude:** root and per-folder `CLAUDE.md`, ADRs 0001–0010,
  `docs/architecture.md`, specs/plans folders, this log, CODEOWNERS (#20).

## Problems and fixes

- `cargo run -p api` became ambiguous after adding the `openapi` binary: set
  `default-run = "api"`.
- A raw string containing `"#` (Swagger UI HTML) ended early: use `r##"..."##`.
- Skeleton services hold the database pool without using it yet; `#[expect(dead_code, reason =
"...WBS-x.y")]` keeps clippy clean and warns the owner to remove it once the first use case
  reads the field.

## Open

- Flutter toolchain and Dart client generation (mobile shell owner).
- Supabase project, staging deployment and secrets (DB & DevOps owner).
- Local S3-compatible storage for profile photos (with WBS-7.1).
- Branch protection with required code-owner reviews (repository owner).
- Shared Claude Code project settings (`.claude/settings.json`) with safe command permissions
  and `.env` read protection.
