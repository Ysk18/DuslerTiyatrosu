# The API for staging and production (WBS-16.2, WBS-16.7; docs/deployment.md).
# Build from the repository root: docker build -f infra/docker/api.Dockerfile .
# The image holds the server and its two operator commands (catalog_import, grant_admin);
# migrations are embedded and run at startup. No secrets: every setting comes from the
# environment at run time (services/api/CLAUDE.md, config.rs).

FROM rust:1-bookworm AS build
WORKDIR /src
COPY . .
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked -p api --bins \
    && mkdir -p /out \
    && cp target/release/api target/release/catalog_import target/release/grant_admin /out/

FROM debian:bookworm-slim
# CA certificates for TLS to Supabase, TMDB and the SMTP server.
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --no-create-home solaris
COPY --from=build /out/ /usr/local/bin/
USER solaris
ENV API_PORT=3000 RUST_LOG=info
EXPOSE 3000
CMD ["api"]
