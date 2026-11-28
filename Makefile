# Project tasks. CI runs format-dry-run, build, test and release.

BINARIES := anonsurf anonsurfd surfer
# CI passes the version it releases; local builds fall back to git describe
ifndef VERSION
VERSION := $(or $(patsubst v%,%,$(shell git describe --tags --match 'v[0-9]*' 2>/dev/null)),0.0.0)
endif
# Linux targets are off until the Linux port is scoped:
# RELEASE_TARGETS := linux-arm32 linux-arm64 linux-x86 linux-x64 macOS-apple-silicon
RELEASE_TARGETS := macOS-apple-silicon

# crates/core/src/args.rs compiles this in, and cargo rebuilds whenever it changes
export PROJECT_VERSION := $(VERSION)

.PHONY: build format format-dry-run test release

build:
	cargo build --locked --workspace

format:
	cargo fmt

format-dry-run:
	cargo fmt --check

test:
	cargo clippy --locked --workspace --all-targets -- -D warnings
	cargo test --locked --workspace

release:
	./scripts/release.sh "$(BINARIES)" $(RELEASE_TARGETS)
