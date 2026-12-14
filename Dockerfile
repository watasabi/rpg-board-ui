# syntax=docker/dockerfile:1

# ---- stage 1: build do cliente web ----
FROM node:18-bookworm AS web
WORKDIR /app/web
COPY apps/web/package.json apps/web/package-lock.json ./
RUN npm ci
COPY apps/web/ ./
RUN npm run build

# ---- stage 2: build do servidor Rust ----
FROM rust:1.95-bookworm AS server
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY .cargo/ .cargo/
COPY crates/ crates/
COPY content/ content/
COPY migrations/ migrations/
RUN cargo build --release -p rpg_server

# ---- stage 3: runtime ----
FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=server /app/target/release/rpg-board-server /app/rpg-board-server
COPY --from=web /app/web/build /app/web

ENV RPG_BIND=0.0.0.0:7420
ENV RPG_WEB_DIR=/app/web
ENV RPG_DB=/data/rpg-board.db
ENV RPG_ALLOW_REGISTRATION=true
ENV RUST_LOG=info

VOLUME ["/data"]
EXPOSE 7420

ENTRYPOINT ["/app/rpg-board-server"]
