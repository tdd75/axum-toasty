# syntax=docker/dockerfile:1

FROM rust:bookworm AS builder

WORKDIR /app

RUN apt-get update \
    && apt-get install -y --no-install-recommends libssl-dev pkg-config \
    && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.lock ./
RUN --mount=type=cache,id=axum-toasty-cargo-registry,target=/usr/local/cargo/registry \
    --mount=type=cache,id=axum-toasty-cargo-git,target=/usr/local/cargo/git \
    cargo fetch --locked

COPY src ./src
COPY Toasty.toml ./Toasty.toml
COPY toasty ./toasty

RUN --mount=type=cache,id=axum-toasty-cargo-registry,target=/usr/local/cargo/registry \
    --mount=type=cache,id=axum-toasty-cargo-git,target=/usr/local/cargo/git \
    --mount=type=cache,id=axum-toasty-target,target=/app/target \
    cargo build --release --locked --bins \
    && mkdir -p /app/bin \
    && cp /app/target/release/axum-toasty /app/bin/axum-toasty \
    && cp /app/target/release/runbook /app/bin/runbook \
    && cp /app/target/release/toasty /app/bin/toasty

FROM debian:bookworm-slim AS runtime

# pg_dump must be at least the server's major version (postgres image in docker-compose).
ARG PG_MAJOR=19

WORKDIR /app

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates libssl3 libsasl2-2 zlib1g poppler-utils ffmpeg curl gnupg \
    && curl -fsSL https://www.postgresql.org/media/keys/ACCC4CF8.asc | gpg --dearmor -o /usr/share/keyrings/pgdg.gpg \
    && echo "deb [signed-by=/usr/share/keyrings/pgdg.gpg] http://apt.postgresql.org/pub/repos/apt bookworm-pgdg main" > /etc/apt/sources.list.d/pgdg.list \
    && apt-get update \
    && apt-get install -y --no-install-recommends postgresql-client-${PG_MAJOR} \
    && apt-get purge -y curl gnupg && apt-get autoremove -y \
    && rm -rf /var/lib/apt/lists/* \
    && mkdir -p /app/logs \
    && useradd --system --uid 10001 --home-dir /app --shell /usr/sbin/nologin app \
    && chown -R app:app /app

COPY --from=builder /app/bin/axum-toasty /app/axum-toasty
COPY --from=builder /app/bin/runbook /app/runbook
COPY --from=builder /app/bin/toasty /usr/local/bin/toasty
COPY --from=builder /app/Toasty.toml /app/Toasty.toml
COPY --from=builder /app/toasty /app/toasty

USER app
