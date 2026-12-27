# Stage 1: Plan
FROM lukemathwalker/cargo-chef:latest AS chef
WORKDIR /app

FROM chef AS planner
COPY . .
RUN cargo chef prepare --bin backend --recipe-path recipe.json

# Stage 2: Build
FROM chef AS builder
ARG CARGO_BUILD_JOBS=2
COPY --from=planner /app/recipe.json recipe.json
RUN CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS} cargo chef cook --release --bin backend --recipe-path recipe.json

COPY . .
RUN CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS} cargo build --release --bin backend --bin migrate

# Stage 3: Runtime — no compiler, package manager, shell, or source tree.
FROM gcr.io/distroless/cc-debian12:nonroot AS runtime
LABEL org.opencontainers.image.title="Crucible backend"
WORKDIR /app
COPY --from=builder /app/target/release/backend /app/backend
COPY --from=builder /app/target/release/migrate /app/migrate
COPY --from=builder /app/backend/migrations /app/migrations
COPY --from=builder /app/backend/.env.example /app/.env

EXPOSE 3000
USER nonroot:nonroot
ENTRYPOINT ["./backend"]
