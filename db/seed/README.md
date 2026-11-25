# Seed data

`*.sql` files in this folder are loaded in alphabetical order by `yarn db:reset` (after all
migrations), so every developer gets the same sample data.

Name files with a numeric prefix, e.g. `010_users.sql`, `020_films.sql`.

Every seeded account has the public password `solaris-demo-2026`, admins included, so
`scripts/db-seed.sh` loads only into a local database (the dev container's `postgres`, or
localhost) and refuses any other host. Never seed staging or production with these accounts; to
load the seed into another database on purpose, set `SEED_ANY_DATABASE=yes` (SEC-OPS-07).
