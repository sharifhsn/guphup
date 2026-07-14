FROM rust:1.96.0-alpine AS builder
RUN apk add --no-cache musl-dev
WORKDIR /app
COPY . .
RUN cargo build --locked --release --bins

FROM alpine:3.22
RUN apk add --no-cache ca-certificates
COPY --from=builder /app/target/release/guphub-control-plane /usr/local/bin/guphub-control-plane
COPY --from=builder /app/target/release/migrate /usr/local/bin/migrate
COPY --from=builder /app/target/release/seed /usr/local/bin/seed
USER 65532:65532
EXPOSE 8080
ENTRYPOINT ["sh", "-c", "case ${GUPHUB_PROCESS:-api} in api) exec guphub-control-plane;; migrate) exec migrate;; seed) exec seed;; *) echo 'GUPHUB_PROCESS must be api, migrate, or seed' >&2; exit 64;; esac"]
