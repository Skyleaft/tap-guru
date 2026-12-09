# Stage 1: Build Frontend (SvelteKit 3 + Bun)
FROM oven/bun:1-alpine AS fe-builder
WORKDIR /app/frontend
COPY frontend/package.json frontend/bun.lock* ./
RUN bun install --frozen-lockfile || bun install
COPY frontend/ ./
RUN bun run build

# Stage 2: Build Backend (Rust + cargo-chef cache)
FROM lukemathwalker/cargo-chef:latest-rust-1-bookworm AS chef
WORKDIR /app/backend

FROM chef AS planner
COPY backend/ ./
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS be-builder
COPY --from=planner /app/backend/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json
COPY backend/ ./
RUN cargo build --release --bin tapguru-backend

# Stage 3: Final Single Runtime Image (Bun + Rust Binary)
FROM oven/bun:1-slim AS runtime
RUN apt-get update && apt-get install -y --no-install-recommends tini ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --create-home appuser

WORKDIR /app
COPY --from=be-builder /app/backend/target/release/tapguru-backend /app/tapguru-backend
COPY --from=fe-builder /app/frontend/build /app/fe
COPY docker/entrypoint.sh /app/entrypoint.sh
RUN sed -i 's/\r$//' /app/entrypoint.sh && chmod +x /app/entrypoint.sh && chown -R appuser:appuser /app

USER appuser
EXPOSE 8080
ENV PORT=8080 FE_HOST=127.0.0.1 FE_PORT=3000 FE_INTERNAL_URL=http://127.0.0.1:3000
HEALTHCHECK --interval=30s --timeout=5s --start-period=15s --retries=3 \
    CMD curl -fsS http://127.0.0.1:8080/api/v1/health || exit 1

ENTRYPOINT ["/usr/bin/tini", "--", "/app/entrypoint.sh"]
