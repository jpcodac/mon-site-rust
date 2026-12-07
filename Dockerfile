# 1. Étape de compilation
FROM rust:slim AS builder
WORKDIR /app
COPY . .
RUN cargo build --release

# 2. Étape d'exécution (image finale minuscule)
FROM debian:bookworm-slim
WORKDIR /app
COPY --from=builder /app/target/release/mon-site-rust /usr/local/bin/mon-site-rust
EXPOSE 3000
CMD ["mon-site-rust"]
