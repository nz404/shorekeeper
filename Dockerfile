FROM rust:1-bookworm AS chef

RUN apt-get update \
    && apt-get install -y --no-install-recommends build-essential pkg-config libssl-dev cmake \
    && rm -rf /var/lib/apt/lists/*
RUN cargo install cargo-chef --locked
WORKDIR /workspace

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder
COPY --from=planner /workspace/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json
COPY . .
RUN cargo build --release -p app

FROM debian:bookworm-slim AS runtime

LABEL org.opencontainers.image.source="https://github.com/nz404/shorekeeper" \
      org.opencontainers.image.description="Shorekeeper Telegram bot and web dashboard" \
      org.opencontainers.image.licenses="MIT"

ENV DEBIAN_FRONTEND=noninteractive
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl iputils-ping libssl3 passwd snmp tzdata \
    && rm -rf /var/lib/apt/lists/* \
    && groupadd --system --gid 10001 shorekeeper \
    && useradd --system --uid 10001 --gid shorekeeper --home-dir /opt/shorekeeper --shell /usr/sbin/nologin shorekeeper \
    && mkdir -p /opt/shorekeeper/backups \
    && chown -R shorekeeper:shorekeeper /opt/shorekeeper

WORKDIR /opt/shorekeeper
COPY --from=builder --chown=shorekeeper:shorekeeper /workspace/target/release/shorekeeper /usr/local/bin/shorekeeper
COPY --chown=shorekeeper:shorekeeper web-public/ /opt/shorekeeper/web-public/

USER shorekeeper:shorekeeper
EXPOSE 3000
HEALTHCHECK --interval=30s --timeout=5s --start-period=60s --retries=3 \
    CMD curl --fail --silent "http://127.0.0.1:${WEB_PORT:-3000}/api/health" || exit 1

ENTRYPOINT ["/usr/local/bin/shorekeeper"]
