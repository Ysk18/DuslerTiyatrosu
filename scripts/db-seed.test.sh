#!/usr/bin/env bash
# Tests for scripts/db-seed.sh: it seeds only local databases unless SEED_ANY_DATABASE=yes.
# A fake psql on PATH records each call, so no database is needed. Run: scripts/db-seed.test.sh
set -uo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

mkdir -p "$work/bin" "$work/repo/db/seed"
cat >"$work/bin/psql" <<'EOF'
#!/usr/bin/env bash
echo "$*" >>"$PSQL_LOG"
EOF
chmod +x "$work/bin/psql"
echo "SELECT 1;" >"$work/repo/db/seed/010_test.sql"

failures=0

# run <expected: seeds|refuses> <DATABASE_URL> [SEED_ANY_DATABASE]
run() {
  local expected="$1" url="$2" any="${3:-}" log="$work/psql.log" status
  rm -f "$log"
  (cd "$work/repo" && PATH="$work/bin:$PATH" PSQL_LOG="$log" DATABASE_URL="$url" \
    SEED_ANY_DATABASE="$any" "$root/scripts/db-seed.sh" >"$work/out" 2>&1)
  status=$?
  if [ "$expected" = seeds ] && [ "$status" -eq 0 ] && [ -s "$log" ]; then
    echo "ok: seeds $url"
  elif [ "$expected" = refuses ] && [ "$status" -ne 0 ] && [ ! -e "$log" ]; then
    if grep -q "secret" "$work/out"; then
      echo "FAIL: the error message shows the password for $url"
      failures=$((failures + 1))
    else
      echo "ok: refuses $url"
    fi
  else
    echo "FAIL: expected '$expected' for '$url' (SEED_ANY_DATABASE='$any'), exit $status"
    sed 's/^/    /' "$work/out"
    failures=$((failures + 1))
  fi
}

# Local databases are seeded: the dev container's `postgres` service, CI's localhost.
run seeds "postgres://solaris:secret@postgres:5432/solaris"
run seeds "postgres://solaris:secret@localhost:5432/solaris"
run seeds "postgres://solaris:secret@127.0.0.1/solaris"
run seeds "postgresql://solaris:secret@[::1]:5432/solaris?sslmode=disable"
run seeds "postgres:///solaris"

# Any other host is refused, and psql is never called.
run refuses "postgres://postgres.abc:secret@aws-0-eu-central-1.pooler.supabase.com:6543/postgres"
run refuses "postgres://solaris:secret@db.example.com/solaris"
run refuses "postgres://solaris:secret@10.0.0.5:5432/solaris"
# A password containing '@' does not hide the real host.
run refuses "postgres://solaris:p@localhost@db.example.com/solaris"
# "localhost" or "postgres" as part of a longer name is not local.
run refuses "postgres://solaris:secret@localhost.example.com/solaris"
run refuses "postgres://solaris:secret@postgres.abc.supabase.co/postgres"
# libpq also takes the host as a parameter, which overrides the one in the URL.
run refuses "postgres:///solaris?host=db.example.com"
run refuses "postgres://solaris:secret@localhost/solaris?sslmode=require&hostaddr=10.0.0.5"

# The explicit switch allows another host.
run seeds "postgres://solaris:secret@db.example.com/solaris" yes
# Only the exact value "yes" counts.
run refuses "postgres://solaris:secret@db.example.com/solaris" 1

if [ "$failures" -ne 0 ]; then
  echo "$failures failure(s)"
  exit 1
fi
echo "all passed"
