# syntax=docker/dockerfile:1
# Production image. The build context is the Laravel app directory:
#   docker build --platform linux/amd64 -f sys/deploy/Dockerfile -t eigo:<tag> sys/laravel
# (run from the repo root; ignore rules: sys/deploy/Dockerfile.dockerignore)

# ---- 1. Frontend assets (public/build) ----
FROM node:22-alpine AS web
WORKDIR /src
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
RUN npm run build

# ---- 2. Release binary (migrations are compiled in) ----
FROM rust:1.100-bookworm AS build
WORKDIR /src
COPY . .
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked \
 && mkdir -p /out && cp target/release/eigo /out/eigo

# ---- 3. Runtime: non-root. Needs public/, resources/views/ and storage/ next to the binary ----
FROM debian:bookworm-slim
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates curl \
 && rm -rf /var/lib/apt/lists/* \
 && useradd --system --uid 10001 --home-dir /app --shell /usr/sbin/nologin app
WORKDIR /app
COPY --from=build /out/eigo /app/eigo
COPY --from=web /src/public /app/public
COPY resources/views /app/resources/views
RUN mkdir -p /app/storage/logs /app/storage/app && chown -R app:app /app/storage
ENV APP_ENV=production \
    APP_DEBUG=false \
    SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8000 \
    LOG_CHANNEL=stderr
EXPOSE 8000
USER app
HEALTHCHECK --interval=15s --timeout=5s --start-period=10s --retries=3 \
    CMD curl -fsS http://127.0.0.1:8000/up >/dev/null || exit 1
ENTRYPOINT ["/app/eigo"]
