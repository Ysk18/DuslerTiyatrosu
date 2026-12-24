# 0031. Staging VM in Sweden Central on a 1 GiB size; the API's own database role

- **Status:** Proposed
- **Date:** 2026-12-07
- **Deciders:** @akifdundar (deployment owner, issue #65)
- **Amended by:** [0033](0033-separate-role-for-migrations.md) (the database role)
- **Amends:** [0025](0025-staging-on-azure.md) (size, region and price)

## Context

ADR 0025 chose `Standard_B2als_v2` (2 vCPU, 4 GiB) in West Europe, about USD 38 a month.
Creating the VM on 2026-12-07 ran into three limits:

- On this subscription West Europe offers no B-series size: `az vm list-skus` marks them
  `NotAvailableForSubscription`. North Europe and Germany West Central list none. Sweden
  Central offers all of them.
- In Sweden Central `Standard_B2ats_v2` (AMD) failed with `AllocationFailed`: Azure had no
  free capacity for it. Azure proposed `Standard_B2ts_v2` (Intel), which worked.
- The budget is small and the VM is needed only until the demo.

The VM runs only Caddy and the Rust API; PostgreSQL is on Supabase (ADR 0004). Nothing heavy
runs on it: the images are built on GitHub's runners.

The Supabase project was made in Stockholm (eu-north-1), next to the VM. The checklist in
`docs/deployment.md` asked for a database role for the API instead of `postgres`
(SEC-OPS-02); it did not say how.

## Decision

- **Size and region:** `Standard_B2ts_v2` (2 vCPU, 1 GiB) in `swedencentral`, now the defaults
  of `infra/azure/create-vm.sh`. Azure's price list on 2026-12-07 (Sweden Central, Linux, pay
  as you go): USD 0.0108 an hour, about USD 7.9 a month, plus about USD 3.65 for the IP and
  USD 2.40 for the disk: about USD 14 a month.
- **Host name:** `solaris-staging.swedencentral.cloudapp.azure.com`.
- **Memory is measured after the first deploy** (`free -h`, `docker stats --no-stream`). If
  the API and Caddy use more than about 700 MB, or the API restarts for lack of memory, the
  VM moves to `Standard_B2als_v2` (4 GiB, about USD 34 a month) with `az vm resize`.
- **Database role:** the API logs in as `solaris_api`, which may create schemas, owns the
  area schemas it creates through its migrations, and keeps `_sqlx_migrations` in its own
  schema `solaris_api`, not in `public`. `postgres` installs `citext` and `pg_trgm` in
  Supabase's `extensions` schema beforehand. The SQL is in `docs/deployment.md`, "Database
  role for the API".

## Consequences

- Staging costs about a third of the 0025 estimate.
- 1 GiB leaves little room. Without swap, running out of memory makes the kernel stop the
  largest process (most likely the API); Docker restarts it, and requests in flight fail.
  Data is not lost: it is on Supabase.
- Production (WBS-16.7) chooses its own size; this record covers staging.
- A flaw in the API reaches only what `solaris_api` owns, not Supabase's own schemas or
  roles. That is still all of Solaris' data, with the right to drop it; two roles are planned
  (SEC-OPS-02, #306). `solaris_api` keeps `CREATE` on the database so later migrations can add schemas.

## Alternatives considered

- **`Standard_B2als_v2` (4 GiB) in Sweden Central:** about USD 34 a month for memory we do
  not expect to use; it stays the fallback.
- **`Standard_B1ms` (1 vCPU, 2 GiB):** the first choice, but this subscription does not list
  it in Sweden Central.
- **ARM sizes (`Standard_B2pts_v2` and others):** cheaper, but the images are built only for
  amd64.
- **The API on Supabase's `postgres` role:** no setup, but a flaw in the API would give full
  control of the database (SEC-OPS-02).
