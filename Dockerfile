# syntax=docker/dockerfile:1

FROM node:24-bookworm-slim AS assets
WORKDIR /app
RUN corepack enable
COPY package.json pnpm-lock.yaml pnpm-workspace.yaml ./
RUN pnpm install --frozen-lockfile
COPY . .
RUN pnpm run build

# cargo-chef splits dependency compilation into its own layer, so a code-only change reuses the cached dependencies.
FROM rust:1-bookworm AS chef
RUN cargo install cargo-chef --locked
WORKDIR /app
# .cargo/config.toml moves build-dir into CARGO_HOME, outside the layers cargo-chef caches.
ENV CARGO_BUILD_BUILD_DIR=/app/target

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder
COPY --from=planner /app/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json
COPY . .
RUN cargo build --release --bin laravel-rust-template

FROM debian:bookworm-slim
# curl is for Coolify's health check, which runs inside the container.
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --create-home --home-dir /app app
WORKDIR /app
COPY --from=builder /app/target/release/laravel-rust-template ./laravel-rust-template
COPY --from=assets /app/public ./public
COPY resources/views ./resources/views
COPY --chown=app:app storage ./storage
USER app

ENV APP_ENV=production \
    APP_DEBUG=false \
    LOG_CHANNEL=stderr \
    SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8000
EXPOSE 8000
HEALTHCHECK --interval=10s --timeout=3s --start-period=10s CMD curl -fsS "http://127.0.0.1:${SERVER_PORT}/up" || exit 1
CMD ["./laravel-rust-template"]
