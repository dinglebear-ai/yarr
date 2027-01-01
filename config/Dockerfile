# syntax=docker/dockerfile:1.7@sha256:a57df69d0ea827fb7266491f2813635de6f17269be881f696fbfdf2d83dda33e
# =============================================================================
# Dockerfile — Build the yarr-mcp container image
#
# Build stages:
#   builder  — Rust compilation with BuildKit cache mounts (fast incremental builds)
#   runtime  — Distroless static runtime with only the binary and CA certificates
# =============================================================================

# ── Stage 1: Builder ──────────────────────────────────────────────────────────
# Builder matches the exact toolchain declared in rust-toolchain.toml. The
# multi-platform manifest digest was resolved from Docker Hub on 2026-08-14;
# Dependabot should propose deliberate digest refreshes.
FROM rust:1.99.1-slim-bookworm@sha256:f2c004e3d2d8b547e8cf7ffbc29205385f4e71d23e53e4e383065db5e9f822cd AS builder

WORKDIR /app

# Build a static executable for the native Linux architecture.
RUN apt-get update && \
    apt-get install -y --no-install-recommends musl-tools=1.2.3-1 && \
    rm -rf /var/lib/apt/lists/* && \
    rustup target add "$(uname -m)-unknown-linux-musl"

# ── Dependency caching layer ──────────────────────────────────────────────────
# Copy the workspace manifests + lockfile first and build a stub binary. This
# lets Docker/BuildKit cache the compiled dependencies as a separate layer —
# subsequent builds that only change src/ skip this expensive step entirely.
#
# The xtask workspace member is kept (with a stub main) rather than stripped:
# stripping it from Cargo.toml while keeping the full Cargo.lock makes `cargo
# build --locked` fail ("cannot update the lock file") because xtask's
# dependencies would have to be pruned from the lock. Keeping the member intact
# means the lockfile matches the manifest, so --locked succeeds. xtask itself is
# never compiled here (-p yarr selects only the main crate).
COPY Cargo.toml Cargo.lock ./
COPY xtask/Cargo.toml xtask/Cargo.toml

RUN --mount=type=cache,id=yarr-cargo-registry,target=/usr/local/cargo/registry,sharing=locked \
    --mount=type=cache,id=yarr-cargo-git,target=/usr/local/cargo/git,sharing=locked \
    --mount=type=cache,id=yarr-cargo-target,target=/app/target,sharing=locked \
    mkdir -p src xtask/src && \
    echo "fn main() {}" > src/main.rs && \
    echo "fn main() {}" > xtask/src/main.rs && \
    cargo build --release --locked -p yarr --target "$(uname -m)-unknown-linux-musl"

# ── Application build ─────────────────────────────────────────────────────────
# Now copy the real source and build the actual binary.
# The `touch src/main.rs` forces Cargo to re-link even when timestamps haven't
# changed (Docker layer caching can confuse Cargo's incremental build detection).
COPY src/ src/
RUN --mount=type=cache,id=yarr-cargo-registry,target=/usr/local/cargo/registry,sharing=locked \
    --mount=type=cache,id=yarr-cargo-git,target=/usr/local/cargo/git,sharing=locked \
    --mount=type=cache,id=yarr-cargo-target,target=/app/target,sharing=locked \
    touch src/main.rs && cargo build --release --locked -p yarr --target "$(uname -m)-unknown-linux-musl" && \
    cp "target/$(uname -m)-unknown-linux-musl/release/yarr" /usr/local/bin/yarr && \
    readelf -l /usr/local/bin/yarr > /tmp/program-headers && \
    ! grep -q INTERP /tmp/program-headers && \
    install -d -m 0750 -o 1000 -g 1000 /runtime-data

# ── Stage 2: Runtime ──────────────────────────────────────────────────────────
# No shell, package manager or dynamic C runtime. Keep CA roots and timezone data.
FROM gcr.io/distroless/static-debian13:nonroot@sha256:8ce6dd87e9823c5b48dcfb2c8604714ccb351ce59607327bcc4957448da279b5

COPY --from=builder --chown=1000:1000 /usr/local/bin/yarr /usr/local/bin/yarr
COPY --from=builder --chown=1000:1000 /runtime-data/ /data/

# Default log level. Override with RUST_LOG env var in docker-compose or at runtime.
ENV RUST_LOG=info

# ENV YARR_MCP_HOST=0.0.0.0
# ENV YARR_MCP_PORT=40070

# Numeric ownership preserves the established host-volume contract without
# requiring passwd/group entries or a privileged startup wrapper.
USER 1000:1000

EXPOSE 40070/tcp

# Readiness requires at least one configured upstream service. It is public and
# local-only inside the container, so orchestration can fail closed on bad config.
HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
  CMD ["/usr/local/bin/yarr", "watch", "--once", "--url", "http://127.0.0.1:40070/ready"]

# MCP registry label — used by Claude Code plugin discovery.
LABEL io.modelcontextprotocol.server.name="ai.dinglebear/yarr-mcp"

# The application is PID 1 and receives signals directly.
ENTRYPOINT ["/usr/local/bin/yarr"]
CMD ["serve", "mcp"]
