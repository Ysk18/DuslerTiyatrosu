# `apps/web` (`@solaris/web`)

React 19 + Vite + TypeScript + Tailwind CSS v4 + Motion. Every user-facing feature plus the
admin and moderation screens (web only).

- **Shell (routing, API client, layout):** WBS-16.3, @cigdemahmet27
- **Design system (cinema theme, shared with Flutter):** WBS-16.5, whole team
- **Feature screens:** each feature's owner (see `/CLAUDE.md`)

## Commands

`yarn dev` (from the repo root, API + web on http://localhost:8080), `yarn lint`,
`yarn typecheck`, `yarn workspace @solaris/web build`.

## Rules

- API types come from `@solaris/api-types` (`Schemas['HealthResponse']`), generated from
  `contracts/openapi.json`. Never write request/response types by hand; if one is missing, add
  it to the Rust DTO and run `yarn api:generate`.
- Call the API with relative paths (`/api/...`, `/ws`): Caddy serves web and API on the same
  origin, so no CORS and no hard-coded hosts.
- Organise code by feature, mirroring the crates and their owners:
  `src/features/<area>/` (`chat`, `profile`, `screenings`, …); shared UI in `src/design/`.
- Handle the API error shape `{"error": {"code", "message"}}` in one place in the API client.
- Works from 360 px wide screens up to desktop; WCAG AA contrast (usability NFR).
- Everything in the bundle is public: `VITE_*` variables are not secrets.
- Tailwind classes for styling; Motion for animations, respecting `prefers-reduced-motion`.
