# Build stage. Rust compiles slowly, so dependencies are built from the manifests
# alone first: editing src/ then reuses that cached layer instead of rebuilding
# every crate.
FROM rust:1.99.0-alpine3.24 AS build
RUN apk add --no-cache musl-dev
WORKDIR /build
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo 'fn main() {}' > src/main.rs && cargo build --release && rm -rf src
COPY src/ src/
# Touching the entry point forces cargo to notice the real sources after the
# placeholder build above.
RUN touch src/main.rs && cargo build --release

# Runtime stage: a statically linked binary needs no toolchain, so the image is
# the binary plus a config file.
FROM alpine:3.24
WORKDIR /app
RUN addgroup -S app && adduser -S app -G app
COPY --from=build /build/target/release/rocket-railway-starter ./app
COPY Rocket.toml ./
USER app
# Rocket reads ROCKET_PORT, Railway provides PORT - this bridges the two.
ENTRYPOINT ["sh", "-c", "exec env ROCKET_PORT=${PORT:-8080} ./app"]
