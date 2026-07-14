FROM rust:1.96.0-alpine AS builder
RUN apk add --no-cache musl-dev
WORKDIR /app
COPY . .
RUN cargo build --locked --release --bins

FROM alpine:3.22
RUN apk add --no-cache ca-certificates
COPY --from=builder /app/target/release/guphup-control-plane /usr/local/bin/guphup-control-plane
COPY --from=builder /app/target/release/migrate /usr/local/bin/migrate
COPY --from=builder /app/target/release/seed /usr/local/bin/seed
USER 65532:65532
EXPOSE 8080
ENTRYPOINT ["sh", "-c", "case ${GUPHUP_PROCESS:-api} in api) exec guphup-control-plane;; migrate) exec migrate;; seed) exec seed;; *) echo 'GUPHUP_PROCESS must be api, migrate, or seed' >&2; exit 64;; esac"]
