# 0007. Web stack

- **Status:** Accepted
- **Date:** 2026-10-17
- **Deciders:** team (charter and Project Plan)

## Decision

React 19 with Vite and TypeScript, Tailwind CSS v4 (`@tailwindcss/vite`), Motion (formerly
Framer Motion) for the cinema-themed animations, ESLint (flat config) and Prettier. API types
come from `@solaris/api-types`. The dev server runs behind Caddy with HMR on port 8080.

## Consequences

- Same-origin API calls (`/api`), no CORS setup.
- The Vite template's oxlint was replaced by ESLint to keep one JavaScript linter in the repo.

## Alternatives considered

- **Next.js:** server rendering is not needed; the Rust API is the backend.
