FROM rust:1.85-alpine AS builder
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release

FROM alpine:3.21
RUN adduser -D -u 10001 sonarris
USER 10001
WORKDIR /data
COPY --from=builder /app/target/release/covert-meta /usr/local/bin/covert-meta
EXPOSE 9093
ENTRYPOINT ["/usr/local/bin/covert-meta"]
