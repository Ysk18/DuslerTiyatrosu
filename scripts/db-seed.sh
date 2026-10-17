#!/usr/bin/env bash
# Loads db/seed/*.sql into $DATABASE_URL in alphabetical order.
set -euo pipefail

shopt -s nullglob
for file in db/seed/*.sql; do
  echo "seeding $file"
  psql "$DATABASE_URL" -v ON_ERROR_STOP=1 --quiet --file "$file"
done
