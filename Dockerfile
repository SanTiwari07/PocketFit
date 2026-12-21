FROM node:24-bookworm-slim AS client
WORKDIR /build/frontend
COPY LICENSE /build/LICENSE
COPY frontend/package*.json ./
RUN npm ci
COPY frontend/ ./
RUN npm run build

FROM rust:1-bookworm AS server
WORKDIR /build/backend
RUN apt-get update && apt-get install -y --no-install-recommends cmake clang nasm \
    && rm -rf /var/lib/apt/lists/*
COPY backend/ ./
RUN cargo build --locked --release -p pocketfit-server

FROM debian:bookworm-slim AS app
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && groupadd --gid 10001 pocketfit \
    && useradd --no-create-home --uid 10001 --gid pocketfit --shell /usr/sbin/nologin pocketfit \
    && install -d -o pocketfit -g pocketfit -m 700 /var/lib/pocketfit
WORKDIR /opt/pocketfit
COPY --from=client /build/frontend/dist/ ./web/
COPY --from=server /build/backend/target/release/pocketfit-server ./
COPY LICENSE ./
USER 10001:10001
ENV PORT=8000 POCKETFIT_HOST=0.0.0.0 POCKETFIT_STATIC_DIR=/opt/pocketfit/web \
    POCKETFIT_DATA_DIR=/var/lib/pocketfit POCKETFIT_TRYON_MODE=mock
EXPOSE 8000
HEALTHCHECK --interval=30s --timeout=5s --retries=3 \
    CMD curl -fsS "http://127.0.0.1:${PORT}/api/health" || exit 1
ENTRYPOINT ["./pocketfit-server"]
