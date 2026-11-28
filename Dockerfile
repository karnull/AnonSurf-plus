FROM debian:trixie-slim@sha256:62bd423aeee912639ca8ee681c2b762cb3e25137e0a92b20be455898a9f034ad AS base

# Configuration
ENV DEBIAN_FRONTEND=noninteractive
USER root

# Install dependencies
RUN apt update && apt upgrade -y \
    && apt install --no-install-recommends -y \
        ca-certificates \
        bash \
        make \
        gcc \
        libc6-dev \
        curl \
        xz-utils \
    && apt clean \
    && apt autoremove \
    && rm -rf /var/lib/apt/lists/*

# zig and cargo-zigbuild cross-compile the release builds
ARG ZIG_VERSION=0.17.0
RUN arch="$(uname -m)" \
    && case "$arch" in \
        x86_64)  sum=1cbe9df9f27e6b78d14ccbca43b6703a404ef79ef1c463de901d7f088d4e2026 ;; \
        aarch64) sum=9e8d11661d4ae3bd57702a3832781e23ad151dde5798e16a5ccd503f65234ff8 ;; \
        *) echo "No zig build pinned for $arch" >&2; exit 1 ;; \
    esac \
    && curl -fsSL -o /tmp/zig.tar.xz "https://ziglang.org/download/$ZIG_VERSION/zig-$arch-linux-$ZIG_VERSION.tar.xz" \
    && echo "$sum  /tmp/zig.tar.xz" | sha256sum -c - \
    && mkdir -p /opt/zig \
    && tar -xJf /tmp/zig.tar.xz -C /opt/zig --strip-components=1 \
    && rm /tmp/zig.tar.xz
ENV PATH=$PATH:/opt/zig

ARG CARGO_ZIGBUILD_VERSION=0.24.1
RUN arch="$(uname -m)" \
    && case "$arch" in \
        x86_64)  sum=32581c8e13f27a807bb244aaaac870522f5b51263c766cf77b1a99771ce9fa5c ;; \
        aarch64) sum=70bb4c9cc71a6d16211b9079996e3cd588671053312adeff4d043499ed887601 ;; \
        *) echo "No cargo-zigbuild build pinned for $arch" >&2; exit 1 ;; \
    esac \
    && release="cargo-zigbuild-$arch-unknown-linux-gnu" \
    && curl -fsSL -o /tmp/cargo-zigbuild.tar.xz \
        "https://github.com/rust-cross/cargo-zigbuild/releases/download/v$CARGO_ZIGBUILD_VERSION/$release.tar.xz" \
    && echo "$sum  /tmp/cargo-zigbuild.tar.xz" | sha256sum -c - \
    && tar -xJf /tmp/cargo-zigbuild.tar.xz -C /usr/local/bin --strip-components=1 "$release/cargo-zigbuild" \
    && rm /tmp/cargo-zigbuild.tar.xz

# Create non-root user
RUN groupadd --gid 1000 user \
    && useradd \
        --uid 1000 \
        --gid user \
        --create-home \
        --home-dir /home/user \
        --shell /bin/bash \
        --skel /etc/skel \
        user \
    && passwd -d user \
    && chown -R user:user /home/user

# Switch to non-root user
USER user
WORKDIR /home/user

# owned by user, so cargo can fill its registry and release.sh can add targets
COPY --from=rust:1.100.0-slim-trixie@sha256:3b199fd6db7d709274df56565b8f4003f9e30d7bfcff9d53148c86053b7855e2 --chown=user:user /usr/local/rustup /usr/local/rustup
COPY --from=rust:1.100.0-slim-trixie@sha256:3b199fd6db7d709274df56565b8f4003f9e30d7bfcff9d53148c86053b7855e2 --chown=user:user /usr/local/cargo /usr/local/cargo
ENV RUSTUP_HOME=/usr/local/rustup \
    CARGO_HOME=/usr/local/cargo \
    PATH=/usr/local/cargo/bin:$PATH
RUN rustup component add rustfmt clippy \
    && cargo --version && cargo zigbuild --version && zig version

# Reset frontend to interactive
ENV DEBIAN_FRONTEND=dialog
