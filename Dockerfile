FROM rust:1.98.1-bookworm AS builder
WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY src/ ./src/

RUN cargo build --locked --release --bin taxifare

FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/taxifare /usr/local/bin/taxifare
ENTRYPOINT ["/usr/local/bin/taxifare"]
