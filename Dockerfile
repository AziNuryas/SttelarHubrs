# StellarHub 2.0 API server (Axum) — multi-stage.
FROM rust:1 AS builder
WORKDIR /app
COPY . .
RUN cargo build --release -p stellarhub-server \
    && cp target/release/stellarhub-server /tmp/stellarhub-server

FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --create-home appuser
COPY --from=builder /tmp/stellarhub-server /usr/local/bin/stellarhub-server
USER appuser
ENV PORT=8080
EXPOSE 8080
CMD ["stellarhub-server"]
