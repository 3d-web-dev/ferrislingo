# syntax=docker/dockerfile:1

# --- Stage 1: Build static Rust + WebAssembly bundle with Trunk ---
FROM rust:1-slim-trixie AS builder

ARG PUBLIC_URL="./"
ARG TRUNK_VERSION="v0.22.2"

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl tar \
    && rm -rf /var/lib/apt/lists/*

RUN rustup target add wasm32-unknown-unknown

# Install prebuilt Trunk matching the container CPU architecture (amd64 or arm64)
RUN ARCH="$(uname -m)" && \
    case "$ARCH" in \
      x86_64)  TRUNK_TARGET="x86_64-unknown-linux-musl" ;; \
      aarch64) TRUNK_TARGET="aarch64-unknown-linux-musl" ;; \
      *) echo "Unsupported architecture: $ARCH" >&2; exit 1 ;; \
    esac && \
    curl -sSfL "https://github.com/trunk-rs/trunk/releases/download/${TRUNK_VERSION}/trunk-${TRUNK_TARGET}.tar.gz" \
      | tar -xz -C /usr/local/bin

WORKDIR /app

# Cache Cargo dependencies before copying app source
COPY Cargo.toml Cargo.lock ./
RUN mkdir -p src && echo "fn main() {}" > src/main.rs && \
    cargo build --release --target wasm32-unknown-unknown && \
    rm -rf src \
      target/wasm32-unknown-unknown/release/.fingerprint/ferrislingo* \
      target/wasm32-unknown-unknown/release/deps/ferrislingo* \
      target/wasm32-unknown-unknown/release/ferrislingo*

# Copy app source and build static dist/
COPY Trunk.toml index.html styles.css ./
COPY src ./src

RUN touch src/main.rs \
    && trunk build --release --public-url "${PUBLIC_URL}" \
    && touch dist/.nojekyll \
    && cp dist/index.html dist/404.html

# --- Stage 2: Minimal static Nginx runtime (~50 MB) ---
FROM nginx:1.27-alpine AS runtime

COPY nginx.conf /etc/nginx/conf.d/default.conf
COPY --from=builder /app/dist /usr/share/nginx/html

EXPOSE 80

HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 \
  CMD wget -qO- http://127.0.0.1/ >/dev/null 2>&1 || exit 1
