FROM docker.io/lukemathwalker/cargo-chef:0.1.78-rust-1.100.1 AS chef

WORKDIR /app

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder
RUN apt-get update && apt-get install -y ca-certificates

COPY --from=planner /app/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json
COPY . .
ARG BUILD_DATE
ARG BUILD_HASH
RUN BUILD_HASH=$BUILD_HASH BUILD_DATE=$BUILD_DATE cargo build --release --locked --bin api

FROM debian:trixie-slim AS runtime
RUN apt-get update && apt-get install -y ca-certificates \
    && update-ca-certificates \
    && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/api /
CMD ["./api"]
