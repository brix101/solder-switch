# syntax=docker/dockerfile:1

# Production image: Rust builds the binary, Node builds the assets, and a small Debian image runs them.
#
#   docker build -t solder-switch .
#   docker run --env-file .env.production -p 8000:8000 solder-switch                # web server
#   docker run --env-file .env.production solder-switch ./solder-switch queue:work   # queue worker
#   docker run --env-file .env.production solder-switch ./solder-switch migrate --force
#
# See docs/going-live.md.

FROM rust:1.100-bookworm AS server
WORKDIR /app
# .cargo/config.toml puts build files in a shared folder outside the project; keep them in target/.
ENV CARGO_BUILD_BUILD_DIR=/app/target
COPY . .
# The cache mounts keep downloaded crates and compiled dependencies between builds.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release --locked \
    && cp target/release/solder-switch /usr/local/bin/solder-switch

FROM node:26-bookworm-slim AS assets
WORKDIR /app
COPY package.json package-lock.json ./
RUN --mount=type=cache,target=/root/.npm npm ci
COPY . .
RUN npm run build

FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*
RUN useradd --system --create-home --home-dir /app app
WORKDIR /app

COPY --from=server /usr/local/bin/solder-switch ./solder-switch
COPY --from=assets /app/public ./public
COPY resources/views ./resources/views
# Logs and local uploads. In production, photos go to S3/R2 (PRODUCT_PHOTOS_DISK=s3), not here.
RUN mkdir -p storage/app/public storage/logs && chown -R app:app storage

USER app
ENV APP_ENV=production \
    APP_DEBUG=false \
    LOG_CHANNEL=stderr \
    SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8000
EXPOSE 8000
CMD ["./solder-switch"]
