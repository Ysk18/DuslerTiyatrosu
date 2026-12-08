#!/usr/bin/env bash
# Builds the app for release (WBS-16.8) against the API at <https-address>:
#   scripts/mobile-release.sh android https://solaris.example   # the signed APK
#   scripts/mobile-release.sh ios https://solaris.example       # the iOS archive, on a Mac
# WEB_BASE_URL=https://… is passed on when the web app has another address (apps/mobile/CLAUDE.md).
# Android signs with the release key named in apps/mobile/android/key.properties, which is
# git-ignored and never committed (SEC-MOB-09); without it the build is refused, since Gradle
# would fall back to the debug key. iOS signs with the team's profile set in Xcode.
set -euo pipefail

usage() {
  echo "usage: scripts/mobile-release.sh android|ios https://<api address>" >&2
  exit 2
}

platform="${1:-}"
address="${2:-}"
[ -n "$platform" ] && [ -n "$address" ] || usage

https_only() {
  case "$2" in
    https://?*) ;;
    *)
      echo "$1 must be an https:// address (SEC-MOB-02): $2" >&2
      exit 2
      ;;
  esac
}
https_only "the API address" "$address"
defines=(--dart-define="API_BASE_URL=$address")
if [ -n "${WEB_BASE_URL:-}" ]; then
  https_only WEB_BASE_URL "$WEB_BASE_URL"
  defines+=(--dart-define="WEB_BASE_URL=$WEB_BASE_URL")
fi

root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root/apps/mobile"

case "$platform" in
  android)
    if [ ! -f android/key.properties ]; then
      echo "apps/mobile/android/key.properties is missing: the release key is needed" >&2
      echo "(see 'Release builds' in apps/mobile/CLAUDE.md)." >&2
      exit 1
    fi
    flutter build apk --release "${defines[@]}"
    echo "APK: apps/mobile/build/app/outputs/flutter-apk/app-release.apk"
    ;;
  ios)
    if [ "${MOBILE_RELEASE_UNAME:-$(uname -s)}" != Darwin ]; then
      echo "The iOS build needs a Mac with Xcode." >&2
      exit 1
    fi
    flutter build ipa --release "${defines[@]}"
    echo "Archive: apps/mobile/build/ios/archive/Runner.xcarchive (open it in Xcode to install on test devices)"
    ;;
  *) usage ;;
esac
