FROM rust:slim-trixie as builder

RUN apt-get update && apt-get install -y --no-install-recommends \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /usr/src/app

COPY Cargo.toml Cargo.lock ./

RUN mkdir src && echo "fn main() {}" > src/main.rs && cargo build --release && rm -rf src

COPY src ./src

RUN touch src/main.rs && cargo build --release && strip /usr/src/app/target/release/ccis_attendance

FROM gcr.io/distroless/cc-debian13

WORKDIR /app

COPY --from=builder /usr/src/app/target/release/ccis_attendance /app/ccis_attendance

EXPOSE 8080

CMD ["./ccis_attendance"]