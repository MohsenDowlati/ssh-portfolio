# ---- build ----
FROM rust:1-alpine AS build
RUN apk add --no-cache musl-dev
WORKDIR /src
# dependency cache layer
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo 'fn main(){}' > src/main.rs \
 && cargo build --release --locked --target x86_64-unknown-linux-musl \
 && rm -rf src
COPY src ./src
RUN touch src/main.rs \
 && cargo build --release --locked --target x86_64-unknown-linux-musl

# ---- runtime: no shell, no libc, no package manager ----
FROM scratch
COPY --from=build /src/target/x86_64-unknown-linux-musl/release/portfolio /portfolio
USER 10001:10001
ENV PORTFOLIO_BIND=0.0.0.0:2222 \
    PORTFOLIO_HOST_KEY=/keys/ssh_host_ed25519_key
EXPOSE 2222
ENTRYPOINT ["/portfolio"]