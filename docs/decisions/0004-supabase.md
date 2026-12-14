# 0004. Supabase as managed PostgreSQL and Storage only

- **Status:** Accepted
- **Date:** 2026-11-06
- **Deciders:** team (Project Plan: "PostgreSQL and Storage on Supabase")

## Context

We need a free hosted PostgreSQL that the whole team and the deployed API can use, and object
storage for profile photos. Supabase offers both on its free plan, plus extra products (Auth,
Data API, Realtime, Edge Functions) that overlap with what the plan asks us to build ourselves.

## Decision

- **Used:** Supabase **PostgreSQL** (staging/production database) and **Storage** (profile
  photos), both accessed only by our Rust API.
- **Not used:** Supabase Auth (authentication is our own work, T-01), the Data API / PostgREST
  (clients talk only to our API), Supabase Realtime (we have `/ws`), Edge Functions, and
  `supabase-js` in the clients.
- **No `supabase/` folder and no Supabase CLI.** The schema is defined by sqlx migrations in
  `db/migrations` and applied by the API on startup (and by CI when deployment is set up).
  Supabase is "just a PostgreSQL server" for the code.
- **Local development:** the dev container's `postgres:17-alpine`, the same major version as
  Supabase. Every member has their own database (`yarn db:reset`). No Supabase services run
  locally.
- **Tables never go in `public`:** every area has its own schema. In the Supabase dashboard,
  turn the Data API off (Project Settings → Data API) so nothing is exposed even by accident.
- **Connection string:** use the **Session pooler** string from the dashboard's _Connect_ dialog
  as `DATABASE_URL`. The direct connection is IPv6 only on the free plan; the transaction
  pooler (port 6543) is meant for serverless clients and does not suit a long-running server
  with prepared statements.
- **Storage:** through Supabase Storage's **S3-compatible endpoint**
  (`https://<project-ref>.storage.supabase.co/storage/v1/s3`, path-style, keys from the
  dashboard, server side only). The `profile` crate's `PhotoStore` uses the S3 API, so the same
  code works against any S3-compatible store. A local S3-compatible container is added with the
  photo upload work (WBS-7.1); MinIO no longer publishes community images, so use an
  alternative such as SeaweedFS.
- **Secrets** (`DATABASE_URL`, S3 keys) live in GitHub Actions secrets and the server
  environment, never in the repository or in AI prompts.

## Consequences

- No vendor lock-in in the code: moving to another PostgreSQL / S3 provider is a configuration
  change.
- The team uses the Supabase dashboard (table editor, SQL editor) to look at the shared data, but
  schema changes still go through migrations and PRs.
- Free plan limits (as of writing: the project pauses after a week without activity, limited
  database and storage size) are risk R-01; mitigation is scheduled `pg_dump` backups and
  keeping the project active before the demo (owner: DB & DevOps).
- Local and production differ only in what Supabase adds around PostgreSQL, which we do not use.

## Alternatives considered

- **Supabase CLI local stack (`supabase start`):** identical to production including Studio, but
  around ten containers, a second migration system next to sqlx, and bind mounts that break
  inside our dev container.
- **Supabase Auth / Data API:** less code, but replaces work the plan assigns to us and splits
  authorization rules between the database (RLS) and the API.
