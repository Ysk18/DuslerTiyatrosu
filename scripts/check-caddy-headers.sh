#!/usr/bin/env bash
# Checks the security headers of the production Caddyfile without a browser (SEC-OPS-04,
# SEC-OPS-06): runs Caddy's image with infra/caddy/Caddyfile and SITE_ADDRESS=:80, asks it for
# the web app and for the API docs page, and checks the answers' headers, also the ones that keep
# a browser from starting an old page after a deploy. Needs Docker and openssl. No bind mount and no published port: the files are copied into the container and the
# requests are made inside it, so it also works in the dev container, whose Docker is the host's.
#
#   scripts/check-caddy-headers.sh                 # serves a one-line page
#   scripts/check-caddy-headers.sh apps/web/dist   # serves the built web app and also checks
#                                                  # that its HTML has no inline script or style
#
# CADDY_IMAGE (default caddy:2-alpine, the released image; infra/docker/web.Dockerfile rebuilds
# its binary) can be overridden, e.g. with a locally built web image.
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
dist="${1:-}"
image="${CADDY_IMAGE:-caddy:2-alpine}"
container="solaris-caddy-check-$$"
work="$(mktemp -d)"
cleanup() {
  docker rm -f "$container" >/dev/null 2>&1 || true
  rm -rf "$work"
}
trap cleanup EXIT

failures=0
fail() {
  echo "FAIL: $*" >&2
  failures=$((failures + 1))
}

# --- The built app: no inline script or style in our own HTML (the policy allows inline styles
# --- only for Google's button, #432). ---------------------------------------------------------
if [ -n "$dist" ]; then
  dist="$(cd "$dist" && pwd)"
  [ -f "$dist/index.html" ] || {
    echo "no $dist/index.html: build the web app first" >&2
    exit 2
  }
  while IFS= read -r page; do
    # A <script> tag without src= is an inline script.
    tags="$(grep -oiE '<script[^>]*>' "$page" || true)"
    if [ -n "$tags" ] && grep -viqE '\ssrc=' <<<"$tags"; then
      fail "inline <script> in ${page#"$dist"/}"
    fi
    if grep -qiE '<style[ >]|\sstyle=' "$page"; then
      fail "inline style in ${page#"$dist"/}"
    fi
  done < <(find "$dist" -name '*.html')
  srv="$dist"
else
  srv="$work/srv"
  mkdir -p "$srv/assets"
  echo '<!doctype html><title>check</title>' >"$srv/index.html"
  echo 'export {};' >"$srv/assets/index-check.js"
fi

# --- Run Caddy with the production Caddyfile. -------------------------------------------------
docker create --name "$container" -e SITE_ADDRESS=:80 "$image" >/dev/null
docker cp "$root/infra/caddy/Caddyfile" "$container:/etc/caddy/Caddyfile" >/dev/null
docker cp "$srv/." "$container:/srv" >/dev/null
docker start "$container" >/dev/null
# The response headers of path $1, asked inside the container with the image's curl (also for
# an error status).
headers_of() {
  docker exec "$container" curl -sS -D - -o /dev/null "http://localhost$1" | tr -d '\r'
}
for _ in $(seq 1 30); do
  docker exec "$container" curl -fsS -o /dev/null http://localhost/ 2>/dev/null && break
  sleep 1
done
docker exec "$container" curl -fsS -o /dev/null http://localhost/ || {
  docker logs "$container" >&2
  echo "Caddy did not answer" >&2
  exit 2
}

# The value of header $2 in the header dump $1 (case-insensitive name).
header() {
  { grep -i "^$2:" <<<"$1" || true; } | head -n 1 | cut -d: -f2- | sed 's/^ *//'
}
# A browser enforces every Content-Security-Policy it gets, so each answer must have one only.
one_policy() { # header dump, label
  local count
  count="$({ grep -ci '^content-security-policy:' <<<"$1" || true; })"
  [ "$count" = 1 ] || fail "$2: $count Content-Security-Policy headers (expected 1)"
}
# The sources of directive $2 in policy $1, one per line ("" when the directive is missing).
directive() {
  tr ';' '\n' <<<"$1" | sed 's/^ *//' | awk -v name="$2" '$1 == name { for (i = 2; i <= NF; i++) print $i }'
}
expect_sources() { # policy, label, directive, sources...
  local policy="$1" label="$2" name="$3"
  shift 3
  local have
  have="$(directive "$policy" "$name")"
  [ -n "$have" ] || {
    fail "$label: no $name"
    return
  }
  for source in "$@"; do
    grep -qxF -- "$source" <<<"$have" || fail "$label: $name lacks $source (has: $(tr "\n" " " <<<"$have"))"
  done
}
refuse_sources() { # policy, label, directive, sources...
  local policy="$1" label="$2" name="$3"
  shift 3
  for source in "$@"; do
    grep -qxF -- "$source" <<<"$(directive "$policy" "$name")" && fail "$label: $name allows $source"
  done
  return 0
}

# --- The web app. -----------------------------------------------------------------------------
app="$(headers_of /)"
host="localhost"
one_policy "$app" "web app"
csp="$(header "$app" Content-Security-Policy)"
if [ -z "$csp" ]; then
  fail "web app: no Content-Security-Policy"
else
  expect_sources "$csp" "web app" default-src "'self'"
  expect_sources "$csp" "web app" script-src "'self'" "https://accounts.google.com/gsi/client"
  # Google's button sets inline styles and a data: logo (#432); scripts stay without them.
  expect_sources "$csp" "web app" style-src "'self'" "'unsafe-inline'" "https://accounts.google.com/gsi/style"
  expect_sources "$csp" "web app" img-src "'self'" "blob:" "data:" "https://image.tmdb.org"
  expect_sources "$csp" "web app" connect-src "'self'" "wss://$host" "https://accounts.google.com/gsi/"
  expect_sources "$csp" "web app" frame-src "https://accounts.google.com/gsi/"
  expect_sources "$csp" "web app" object-src "'none'"
  expect_sources "$csp" "web app" base-uri "'none'"
  expect_sources "$csp" "web app" frame-ancestors "'none'"
  expect_sources "$csp" "web app" form-action "'self'"
  for kind in default-src script-src; do
    refuse_sources "$csp" "web app" "$kind" "'unsafe-inline'" "'unsafe-eval'" "*" "data:" "http:" "https:"
  done
  refuse_sources "$csp" "web app" style-src "'unsafe-eval'" "*" "data:" "http:" "https:"
  refuse_sources "$csp" "web app" img-src "*" "http:" "https:"
fi
[ "$(header "$app" Cross-Origin-Opener-Policy)" = "same-origin-allow-popups" ] ||
  fail "web app: Cross-Origin-Opener-Policy is not same-origin-allow-popups"
[ "$(header "$app" X-Content-Type-Options)" = "nosniff" ] || fail "web app: no X-Content-Type-Options"
[ "$(header "$app" X-Frame-Options)" = "DENY" ] || fail "web app: X-Frame-Options is not DENY"
[ -n "$(header "$app" Strict-Transport-Security)" ] || fail "web app: no Strict-Transport-Security"
[ -n "$(header "$app" Referrer-Policy)" ] || fail "web app: no Referrer-Policy"
[ -z "$(header "$app" Server)" ] || fail "web app: the Server header is sent"

# --- The browser's cache. After a deploy the old files in /assets are gone. A browser that starts
# --- a page it kept then asks for one of them, and the visitor sees an empty page. -------------
status() { # header dump
  head -n 1 <<<"$1" | cut -d' ' -f2
}
for path in / /coming-soon /favicon.svg; do
  [ "$(header "$(headers_of "$path")" Cache-Control)" = "no-cache" ] ||
    fail "$path: Cache-Control is not no-cache, so a browser may show it without asking"
done
asset="/assets/$(cd "$srv/assets" && find . -name '*.js' | head -n 1 | cut -c3-)"
kept="$(headers_of "$asset")"
[ "$(status "$kept")" = 200 ] || fail "$asset: status $(status "$kept") (expected 200)"
[ "$(header "$kept" Cache-Control)" = "public, max-age=31536000, immutable" ] ||
  fail "$asset: a file with its hash in its name is not kept by the browser"
gone="$(headers_of /assets/index-gone.js)"
[ "$(status "$gone")" = 404 ] ||
  fail "a missing file in /assets: status $(status "$gone") (expected 404, not the page)"
[ "$(header "$gone" Cache-Control)" = "no-store" ] || fail "a missing file in /assets may be kept"
one_policy "$gone" "a missing file in /assets"

# --- The API docs page (Swagger UI from unpkg and one inline script, served by the API). ------
# No API runs here, so Caddy answers 502; the headers are what is checked.
docs="$(headers_of /api/docs)"
one_policy "$docs" "API docs"
docs_csp="$(header "$docs" Content-Security-Policy)"
inline="$(sed -n 's|^ *<script>\(.*\)</script>$|\1|p' "$root/services/api/src/openapi.rs")"
[ -n "$inline" ] || fail "no inline script found in services/api/src/openapi.rs"
hash="'sha256-$(printf '%s' "$inline" | openssl dgst -sha256 -binary | base64)'"
version="$(grep -oE 'swagger-ui-dist@[0-9.]+' "$root/services/api/src/openapi.rs" | head -n 1)"
if [ -z "$docs_csp" ]; then
  fail "API docs: no Content-Security-Policy"
else
  expect_sources "$docs_csp" "API docs" script-src "https://unpkg.com/$version/" "$hash"
  expect_sources "$docs_csp" "API docs" connect-src "'self'"
  expect_sources "$docs_csp" "API docs" frame-ancestors "'none'"
  refuse_sources "$docs_csp" "API docs" script-src "'unsafe-inline'" "'unsafe-eval'" "*" "https://unpkg.com"
fi

if [ "$failures" -gt 0 ]; then
  echo "$failures header check(s) failed" >&2
  exit 1
fi
echo "Caddy security headers: ok"
