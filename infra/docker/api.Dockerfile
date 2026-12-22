# The API for staging and production (WBS-16.2, WBS-16.7; docs/deployment.md).
# Build from the repository root: docker build -f infra/docker/api.Dockerfile .
# The image holds the server, `migrate` (run by the deploy before the server starts; ADR 0033) and
# the operator commands (catalog_import, grant_admin, staging_demo_seed); migrations are embedded. No secrets: every setting comes from the
# environment at run time (services/api/CLAUDE.md, config.rs).

FROM rust:1-bookworm AS build
WORKDIR /src
COPY . .
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked -p api --bins \
    && mkdir -p /out \
    && cp target/release/api target/release/catalog_import target/release/grant_admin \
       target/release/staging_demo_seed target/release/migrate /out/

# Distroless: only glibc, the CA certificates and a non-root user (uid 65532). No shell, package
# manager or system tools, so the image carries no OS packages to patch (scanned with Trivy).
FROM gcr.io/distroless/cc-debian12:nonroot
COPY --from=build /out/ /usr/local/bin/
ENV API_PORT=3000 RUST_LOG=info
EXPOSE 3000
CMD ["/usr/local/bin/api"]
