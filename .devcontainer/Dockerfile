FROM mcr.microsoft.com/devcontainers/rust:1-bookworm

# Node.js 22 LTS + Corepack (Yarn version comes from package.json "packageManager")
COPY --from=node:22-bookworm-slim /usr/local/bin/node /usr/local/bin/node
COPY --from=node:22-bookworm-slim /usr/local/lib/node_modules /usr/local/lib/node_modules
RUN ln -s ../lib/node_modules/npm/bin/npm-cli.js /usr/local/bin/npm \
    && ln -s ../lib/node_modules/npm/bin/npx-cli.js /usr/local/bin/npx \
    && ln -s ../lib/node_modules/corepack/dist/corepack.js /usr/local/bin/corepack \
    && corepack enable

RUN apt-get update \
    && apt-get install -y --no-install-recommends postgresql-client \
    && rm -rf /var/lib/apt/lists/*

USER vscode

# Rust dev tools: file watcher for hot reload, sqlx migrations CLI
RUN cargo install --locked watchexec-cli \
    && cargo install --locked sqlx-cli --no-default-features --features rustls,postgres \
    && rm -rf /usr/local/cargo/registry

# Flutter SDK for the mobile app: analyze, test and code generation (apps/mobile/CLAUDE.md).
# The app itself runs on a simulator or phone from the host's Flutter (apps/mobile/README.md).
# A git checkout, because Flutter publishes Linux archives for x64 only and Apple-silicon Macs
# run this container as arm64. Keep the version equal to the Mobile job in .github/workflows/ci.yml.
ARG FLUTTER_VERSION=3.47.9
RUN git clone --quiet --depth 1 --branch ${FLUTTER_VERSION} https://github.com/flutter/flutter.git /home/vscode/flutter \
    && /home/vscode/flutter/bin/flutter --disable-analytics \
    && /home/vscode/flutter/bin/dart --disable-analytics \
    && /home/vscode/flutter/bin/flutter --version
ENV PATH="/home/vscode/flutter/bin:${PATH}"

ENV COREPACK_ENABLE_DOWNLOAD_PROMPT=0
