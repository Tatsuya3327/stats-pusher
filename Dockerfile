FROM rust:bookworm AS builder
RUN apt-get update && apt-get install -y cmake g++
WORKDIR /usr/src/stats-pusher
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /usr/src/stats-pusher/target/release/stats-pusher /usr/local/bin/stats-pusher
CMD ["stats-pusher"]
