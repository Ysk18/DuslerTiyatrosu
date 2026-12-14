#!/usr/bin/env bash
# Loads db/seed/*.sql into $DATABASE_URL in alphabetical order.
#
# The seed has demo accounts with a public password, admins included, so it loads only into a
# local database: the dev container's `postgres` service or localhost. To seed any other
# database on purpose, set SEED_ANY_DATABASE=yes. Tests: scripts/db-seed.test.sh.
set -euo pipefail

# The host of a postgres:// URL: after the last '@' of the authority (a password may contain
# '@'), without the port or IPv6 brackets. Empty for a Unix socket (postgres:///db).
url="${DATABASE_URL#*://}"
authority="${url%%/*}"
authority="${authority%%\?*}"
host="${authority##*@}"
if [[ "$host" == \[* ]]; then
  host="${host#[}"
  host="${host%%]*}"
else
  host="${host%%:*}"
fi

# libpq also reads `host` and `hostaddr` from the query, overriding the URL's host; a URL with
# either is treated as remote.
case "$url" in
  *\?host=* | *\&host=* | *\?hostaddr=* | *\&hostaddr=*) host="the host in the URL's query" ;;
esac

case "$host" in
  "" | postgres | localhost | 127.0.0.1 | ::1) ;;
  *)
    if [ "${SEED_ANY_DATABASE:-}" != yes ]; then
      echo "db-seed: refusing to seed the database on '$host'." >&2
      echo "The seed has demo accounts with a public password (admins included); it is for" >&2
      echo "local databases only. Set SEED_ANY_DATABASE=yes to seed this one on purpose." >&2
      exit 1
    fi
    echo "db-seed: SEED_ANY_DATABASE=yes, seeding '$host'." >&2
    ;;
esac

shopt -s nullglob
for file in db/seed/*.sql; do
  echo "seeding $file"
  psql "$DATABASE_URL" -v ON_ERROR_STOP=1 --quiet --file "$file"
done
