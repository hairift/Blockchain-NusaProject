# ---------------------------------------------------------------- build web --
FROM rust:1-slim-bookworm AS web

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/*

RUN rustup target add wasm32-unknown-unknown \
    && cargo install trunk --locked

WORKDIR /app
COPY . .

WORKDIR /app/apps/nusachain-web
RUN trunk build --release

# -------------------------------------------------------------- build node --
FROM rust:1-slim-bookworm AS node

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY . .

RUN cargo build --release --bin nusachain

# ------------------------------------------------------------------ runtime --
FROM debian:bookworm-slim AS akhir

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates tini \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --create-home --home-dir /app --shell /usr/sbin/nologin nusachain

WORKDIR /app

COPY --from=node /app/target/release/nusachain /usr/local/bin/nusachain
COPY --from=web /app/apps/nusachain-web/dist /app/web

RUN mkdir -p /app/data && chown -R nusachain:nusachain /app

USER nusachain

ENV NUSACHAIN_DATA=/app/data/nusachain.redb \
    NUSACHAIN_WEB_DIST=/app/web \
    NUSACHAIN_BIND=0.0.0.0 \
    NUSACHAIN_PORT=3000 \
    RUST_LOG=nusachain=info

EXPOSE 3000
VOLUME ["/app/data"]

ENTRYPOINT ["/usr/bin/tini", "--"]
CMD ["nusachain"]
