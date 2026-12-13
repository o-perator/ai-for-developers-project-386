FROM rust:1.85-slim-bookworm

WORKDIR /app

COPY Cargo.toml ./
COPY Cargo.lock ./
COPY src ./src

RUN rustup component add rustfmt clippy && cargo build

CMD ["cargo", "run"]
