# Caddy with the built web app, for staging and production (WBS-16.2, WBS-16.7;
# docs/deployment.md). Build from the repository root: docker build -f infra/docker/web.Dockerfile .
# Caddy serves the React app, forwards /api and /ws to the API container, and gets the TLS
# certificate for SITE_ADDRESS by itself.

# The Caddy release whose source is rebuilt below and whose image is the base. Bump both together.
ARG CADDY_VERSION=2.11.9

FROM node:22-bookworm-slim AS build
WORKDIR /src
RUN corepack enable
COPY . .
RUN --mount=type=cache,target=/root/.yarn/berry/cache \
    yarn install --immutable \
    && yarn workspace @solaris/web build

# Caddy rebuilt from its release tag with the builder image's Go and newer versions of two
# dependencies (SEC-OPS-05); go also moves the golang.org/x modules they need (crypto, sys,
# text, term, sync) to newer versions. The released binary of 2.11.9 is built with Go 1.27.3 and
# golang.org/x/net 0.60, which have fixed HIGH vulnerabilities (Go stdlib: fixed in 1.27.5;
# x/net CVE-2026-97044, CVE-2026-97047, CVE-2026-78661: fixed in 0.64) and klauspost/compress
# 1.20.1 (CVE-2026-116591: fixed in 1.20.2). Checked 2026-12-20: no Caddy release has them yet.
# Once one does, drop this stage and the COPY below, and bump CADDY_VERSION.
FROM caddy:${CADDY_VERSION}-builder-alpine AS caddy
ARG CADDY_VERSION
RUN xcaddy build "v${CADDY_VERSION}" --output /usr/bin/caddy \
    --replace golang.org/x/net=golang.org/x/net@v0.64.0 \
    --replace github.com/klauspost/compress=github.com/klauspost/compress@v1.20.2

FROM caddy:${CADDY_VERSION}-alpine
# The Caddy image is rebuilt only now and then, so take Alpine's security fixes when ours is
# built; otherwise the image scan stops the deploy on fixes the base image does not carry yet
# (SEC-OPS-05). The deploy workflow passes a new APK_UPGRADE_RUN on every run, so the layer
# cache cannot replay an older upgrade.
ARG APK_UPGRADE_RUN=local
RUN apk upgrade --no-cache
# Same capability as the released binary: binding ports 80 and 443 without being root.
COPY --from=caddy /usr/bin/caddy /usr/bin/caddy
RUN setcap cap_net_bind_service=+ep /usr/bin/caddy
COPY infra/caddy/Caddyfile /etc/caddy/Caddyfile
COPY --from=build /src/apps/web/dist /srv
