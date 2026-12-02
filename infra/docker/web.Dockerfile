# Caddy with the built web app, for staging and production (WBS-16.2, WBS-16.7;
# docs/deployment.md). Build from the repository root: docker build -f infra/docker/web.Dockerfile .
# Caddy serves the React app, forwards /api and /ws to the API container, and gets the TLS
# certificate for SITE_ADDRESS by itself.

FROM node:22-bookworm-slim AS build
WORKDIR /src
RUN corepack enable
COPY . .
RUN --mount=type=cache,target=/root/.yarn/berry/cache \
    yarn install --immutable \
    && yarn workspace @solaris/web build

FROM caddy:2-alpine
# The Caddy image is rebuilt only now and then, so take Alpine's security fixes when ours is
# built; otherwise the image scan stops the deploy on fixes the base image does not carry yet
# (SEC-OPS-05).
RUN apk upgrade --no-cache
COPY infra/caddy/Caddyfile /etc/caddy/Caddyfile
COPY --from=build /src/apps/web/dist /srv
