#!/usr/bin/env bash
# Builds every binary for each release target into dist/: Apple targets natively on
# macOS, everything else cross-compiled with cargo-zigbuild.
# Usage: scripts/release.sh "<binary...>" [target...]

set -euo pipefail
cd "$(dirname "$0")/.."

rust_target() {
    case "$1" in
        windows-arm64)       echo "aarch64-pc-windows-gnullvm" ;;
        windows-x86)         echo "i686-pc-windows-gnu" ;;
        windows-x64)         echo "x86_64-pc-windows-gnu" ;;
        linux-arm32)         echo "armv7-unknown-linux-musleabihf" ;;
        linux-arm64)         echo "aarch64-unknown-linux-musl" ;;
        linux-x86)           echo "i686-unknown-linux-musl" ;;
        linux-x64)           echo "x86_64-unknown-linux-musl" ;;
        macOS-intel)         echo "x86_64-apple-darwin" ;;
        macOS-apple-silicon) echo "aarch64-apple-darwin" ;;
        *) echo "Unknown release target: $1" >&2; return 1 ;;
    esac
}

read -r -a binaries <<< "$1"
shift
host="$(uname -s)"

# the gnullvm standard library unwinds with libunwind, which zig only links when asked
export CARGO_TARGET_AARCH64_PC_WINDOWS_GNULLVM_RUSTFLAGS="-C link-arg=-lunwind"

rm -rf dist
mkdir -p dist
for target in "$@"; do
    triple="$(rust_target "$target")"
    suffix=""
    if [[ "$target" == windows-* ]]; then
        suffix=".exe"
    fi
    if [[ "$triple" == *-apple-darwin ]]; then
        # zig cannot link Apple frameworks, so Apple targets build only on a Mac
        if [[ "$host" != Darwin ]]; then
            echo "Skipping $target: it builds only on macOS"
            continue
        fi
        echo "Building $target"
        rustup target add "$triple"
        cargo build --locked --release --workspace --target "$triple"
    else
        echo "Building $target"
        rustup target add "$triple"
        # Linux builds link musl statically, so they run on any distribution
        cargo zigbuild --locked --release --workspace --target "$triple"
    fi
    for binary in "${binaries[@]}"; do
        cp "target/$triple/release/$binary$suffix" "dist/$binary-$target$suffix"
    done
done
