FROM rust:1.94.1-slim-bookworm AS builder
WORKDIR /workspace
COPY Cargo.toml Cargo.lock ./
COPY apps/api/Cargo.toml apps/api/Cargo.toml
COPY apps/worker/Cargo.toml apps/worker/Cargo.toml
COPY apps/api/src apps/api/src
COPY apps/worker/src apps/worker/src
RUN cargo build --release -p codex-drive-api

FROM debian:bookworm-slim
RUN apt-get update && apt-get install --no-install-recommends -y ca-certificates curl && rm -rf /var/lib/apt/lists/*
COPY --from=builder /workspace/target/release/codex-drive-api /usr/local/bin/codex-drive-api
EXPOSE 8080
USER 65532:65532
ENTRYPOINT ["/usr/local/bin/codex-drive-api"]
