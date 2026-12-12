FROM rust:1.94.0-slim AS builder

WORKDIR /usr/src/

COPY . .

RUN cargo build --release

FROM debian:bookworm-slim

WORKDIR /usr/app

COPY --from=builder /usr/src/assets assets
COPY --from=builder /usr/src/config config
COPY --from=builder /usr/src/target/release/tienda-cli tienda-cli

ENTRYPOINT ["/usr/app/tienda-cli"]
CMD ["start"]
