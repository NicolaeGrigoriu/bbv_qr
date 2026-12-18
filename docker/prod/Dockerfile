# Production image: multi-stage build -> small Debian runtime with a single binary.
ARG RUST_VERSION=1
ARG NODE_VERSION=24

FROM node:${NODE_VERSION}-trixie-slim AS node

# ---- builder: compile Rust binary and frontend assets -------------------------
FROM rust:${RUST_VERSION}-trixie AS builder
RUN apt-get update \
 && apt-get install -y --no-install-recommends pkg-config libssl-dev \
 && rm -rf /var/lib/apt/lists/*
COPY --from=node /usr/local/bin/node /usr/local/bin/node
COPY --from=node /usr/local/lib/node_modules /usr/local/lib/node_modules
RUN ln -s ../lib/node_modules/npm/bin/npm-cli.js /usr/local/bin/npm \
 && ln -s ../lib/node_modules/npm/bin/npx-cli.js /usr/local/bin/npx

WORKDIR /src

COPY package.json package-lock.json* ./
RUN --mount=type=cache,target=/root/.npm npm ci

COPY . .

RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/build \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked \
 && BIN="$(cargo metadata --no-deps --format-version 1 | sed -n 's/.*"targets":\[{[^}]*"kind":\["bin"\][^}]*"name":"\([^"]*\)".*/\1/p' | head -1)" \
 && BIN="${BIN:-$(sed -n 's/^name *= *"\(.*\)"/\1/p' Cargo.toml | head -1)}" \
 && echo "binary: $BIN" && cp "target/release/$BIN" /src/server

RUN npm run build

# ---- runtime -------------------------------------------------------------------
FROM debian:trixie-slim AS runtime
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates curl libssl3t64 \
 && rm -rf /var/lib/apt/lists/* \
 && useradd -r -u 10001 -m -d /app app

WORKDIR /app
COPY --from=builder --chown=app:app /src/server ./server
COPY --from=builder --chown=app:app /src/public ./public
COPY --from=builder --chown=app:app /src/resources/views ./resources/views
COPY --from=builder --chown=app:app /src/storage ./storage

USER app
ENV APP_ENV=production \
    APP_DEBUG=false \
    SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8000 \
    LOG_FORMAT=json

EXPOSE 8000
HEALTHCHECK --interval=10s --timeout=3s --start-period=10s --retries=5 \
  CMD curl -fsS http://127.0.0.1:8000/up || exit 1

# No args = serve. Override the command for console tasks, e.g. ["queue:work"] or ["migrate","--force"].
ENTRYPOINT ["/app/server"]
