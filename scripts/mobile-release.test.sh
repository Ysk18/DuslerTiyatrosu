#!/usr/bin/env bash
# Tests for scripts/mobile-release.sh (WBS-16.8): it builds only with an https API address, the
# Android APK only with the release key (apps/mobile/android/key.properties), and never prints
# the key's passwords. A fake flutter on PATH records each call, so no SDK is needed.
# Run: scripts/mobile-release.test.sh
set -uo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

mkdir -p "$work/bin" "$work/repo/scripts" "$work/repo/apps/mobile/android"
cp "$root/scripts/mobile-release.sh" "$work/repo/scripts/"
cat >"$work/bin/flutter" <<'FAKE'
#!/usr/bin/env bash
echo "$(pwd) $*" >>"$FLUTTER_LOG"
FAKE
chmod +x "$work/bin/flutter"
key="$work/repo/apps/mobile/android/key.properties"
log="$work/flutter.log"

failures=0
fail() {
  echo "FAIL: $1"
  sed 's/^/    /' "$work/out"
  failures=$((failures + 1))
}

# release <args...>: runs the script in the copy, as uname says $UNAME; sets $status.
release() {
  rm -f "$log"
  (cd "$work/repo" && PATH="$work/bin:$PATH" FLUTTER_LOG="$log" \
    MOBILE_RELEASE_UNAME="${UNAME:-Linux}" scripts/mobile-release.sh "$@" >"$work/out" 2>&1)
  status=$?
}

# refuses <reason> <args...>: the script fails and flutter is never called.
refuses() {
  local reason="$1"
  shift
  release "$@"
  if [ "$status" -ne 0 ] && [ ! -e "$log" ]; then
    echo "ok: refuses $reason"
  else
    fail "expected a refusal ($reason) for '$*', exit $status"
  fi
}

printf 'storePassword=s3cret-store\nkeyPassword=s3cret-key\nkeyAlias=solaris\nstoreFile=/keys/solaris.jks\n' >"$key"

# The address: https only (SEC-MOB-02), and required.
refuses "no address" android
refuses "an http address" android http://solaris.example
refuses "a bare host" android solaris.example
refuses "an unknown platform" windows https://solaris.example

# The Android build needs the release key; without it Gradle would sign with the debug key.
mv "$key" "$key.off"
refuses "android without key.properties" android https://solaris.example
mv "$key.off" "$key"

# Android: one release APK with the address, built in apps/mobile.
release android https://solaris.example
if [ "$status" -eq 0 ] && grep -q "apps/mobile build apk --release --dart-define=API_BASE_URL=https://solaris.example$" "$log"; then
  echo "ok: builds the release APK"
else
  fail "android build, exit $status"
fi
if grep -q "s3cret" "$work/out"; then
  fail "the output shows a key password"
else
  echo "ok: no password in the output"
fi

# WEB_BASE_URL is passed on when it is set, and must be https too.
WEB_BASE_URL=https://www.solaris.example release android https://api.solaris.example
if grep -q "dart-define=API_BASE_URL=https://api.solaris.example --dart-define=WEB_BASE_URL=https://www.solaris.example$" "$log"; then
  echo "ok: passes WEB_BASE_URL"
else
  fail "WEB_BASE_URL was not passed, exit $status"
fi
WEB_BASE_URL=http://www.solaris.example refuses "an http WEB_BASE_URL" android https://solaris.example

# iOS builds only on a Mac (Xcode signs with the team's profile).
refuses "ios on Linux" ios https://solaris.example
UNAME=Darwin release ios https://solaris.example
if [ "$status" -eq 0 ] && grep -q "apps/mobile build ipa --release --dart-define=API_BASE_URL=https://solaris.example$" "$log"; then
  echo "ok: builds the iOS archive on a Mac"
else
  fail "ios build on a Mac, exit $status"
fi

if [ "$failures" -ne 0 ]; then
  echo "$failures failure(s)"
  exit 1
fi
echo "all mobile-release tests passed"
