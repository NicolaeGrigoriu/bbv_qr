# Development image: Rust toolchain + Node LTS + Laravel CLI.
# Runs `laravel dev` (web server + queue worker + Vite, with hot reload).
ARG RUST_VERSION=1
ARG NODE_VERSION=24

FROM node:${NODE_VERSION}-trixie-slim AS node

FROM rust:${RUST_VERSION}-trixie

ARG UID=1000
ARG GID=1000

RUN apt-get update \
 && apt-get install -y --no-install-recommends git curl ca-certificates pkg-config libssl-dev postgresql-client unzip \
 && rm -rf /var/lib/apt/lists/* \
 && rustup component add rustfmt clippy

# Node.js (copied from the official image, no curl|bash).
COPY --from=node /usr/local/bin/node /usr/local/bin/node
COPY --from=node /usr/local/lib/node_modules /usr/local/lib/node_modules
COPY --from=node /usr/local/include/node /usr/local/include/node
RUN ln -s ../lib/node_modules/npm/bin/npm-cli.js /usr/local/bin/npm \
 && ln -s ../lib/node_modules/npm/bin/npx-cli.js /usr/local/bin/npx \
 && node --version && npm --version

# Non-root user matching the host UID/GID, so bind-mounted files stay yours.
RUN groupadd -g ${GID} dev && useradd -m -u ${UID} -g ${GID} -s /bin/bash dev \
 && mkdir -p /cargo /workspace && chown dev:dev /cargo /workspace

USER dev

# Laravel CLI (official installer -> ~/.laravel/bin).
RUN curl -fsSL https://laravel.com/install.sh | sh
ENV PATH="/home/dev/.laravel/bin:${PATH}"

# Cargo registry + build cache live in the `cargo-home` volume (rustup/cargo binaries stay in /usr/local/cargo/bin).
ENV CARGO_HOME=/cargo \
    SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8000

WORKDIR /workspace
EXPOSE 8000 5173
CMD ["laravel", "dev"]
