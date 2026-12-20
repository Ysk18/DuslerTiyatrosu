# The image scan failed on fixes `apk upgrade` already had: the layer cache replayed it

**Where:** the `Deploy` workflow on `develop` (runs 50534652300 and 50637915776), job "Image (web)",
step "Scan for known vulnerabilities".

## What went wrong

Trivy found busybox, busybox-binsh and ssl_client 1.37.0-r31 in the web image (CVE-2026-124747,
fixed in r35). `infra/docker/web.Dockerfile` runs `apk upgrade --no-cache` exactly so that Alpine
fixes arrive before the Caddy image is rebuilt, and a fresh `apk upgrade` on the same base did
install r35. But the build log showed `RUN apk upgrade --no-cache` as `CACHED`: the job builds with
`cache-from: type=gha`, and neither the base image digest nor the instruction had changed, so
BuildKit replayed the upgrade layer from an earlier run with the old packages.

In the same run the Caddy 2.11.9 binary itself had HIGH findings (Go 1.27.3, golang.org/x/net
0.60), and no Caddy release had the fixes yet.

## What we do now

- The web Dockerfile declares `ARG APK_UPGRADE_RUN` right before `apk upgrade`, and the workflow
  passes `run_id-run_attempt`, so the upgrade layer is rebuilt on every run. The yarn and Caddy
  stages still come from the cache.
- While the released Caddy binary has fixed Go or module vulnerabilities, the image rebuilds the
  same release with `xcaddy` and the fixed versions (SEC-OPS-05). Remove that stage once a release
  carries them.
- A `RUN` whose result should change over time (upgrades, downloads of "latest") needs an input
  that changes too, or the layer cache keeps the first result.
