FROM rust:1-bookworm AS builder
WORKDIR /app

COPY Cargo.toml ./
COPY crates ./crates

# Workspace simplificado para compilar únicamente los crates del servidor
RUN sed -i '/apps\/desktop\/src-tauri/d' Cargo.toml && \
    cargo build --release -p vault-server

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/vault-server /usr/local/bin/vault-server

ENV PORT=8080
EXPOSE 8080
CMD ["vault-server"]
