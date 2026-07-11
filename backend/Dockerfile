FROM rust:1.96.0-bookworm AS builder
WORKDIR /app
COPY . .
RUN cargo build --locked --release --bins

FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates wget \
    && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/guphup-control-plane /usr/local/bin/guphup-control-plane
COPY --from=builder /app/target/release/migrate /usr/local/bin/migrate
COPY --from=builder /app/target/release/seed /usr/local/bin/seed
USER 65532:65532
EXPOSE 8080
ENTRYPOINT ["sh", "-c", "case ${GUPHUP_PROCESS:-api} in api) exec guphup-control-plane;; migrate) exec migrate;; seed) exec seed;; *) echo 'GUPHUP_PROCESS must be api, migrate, or seed' >&2; exit 64;; esac"]
