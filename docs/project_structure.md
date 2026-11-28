# Anonsurf+ Structure

## Overview

Anonsurf+ routes all of a Mac's traffic through Tor, following the commands of
Parrot's AnonSurf. The repository is a Cargo workspace laid out as in
[architecture.md](architecture.md). So far only the help and version of each
binary work; the crates hold no AnonSurf behaviour yet.

## Top-Level Layout

| Path | Contents |
|---|---|
| `Cargo.toml` | Workspace manifest: members, shared package settings, release profile |
| `rust-toolchain.toml` | The pinned Rust toolchain, shared by the dev container and the macOS runner |
| `crates/` | One directory per crate, described below |
| `docs/` | Design and structure documentation |
| `scripts/release.sh` | Builds every binary for each release target into `dist/` |
| `Makefile` | Build, format, test and release tasks, as run by CI |
| `Dockerfile`, `.devcontainer/` | The Linux build container CI runs in |
| `.github/workflows/ci.yml` | CI: checks in the dev container and on a macOS runner, then release |

## Crates

| Crate | Kind | Responsibility |
|---|---|---|
| `crates/anonsurf` | binary `anonsurf` | The command line |
| `crates/anonsurfd` | binary `anonsurfd` | The root daemon |
| `crates/surfer` | binary `surfer` | The unprivileged data plane |
| `crates/core` | library `anonsurf-core` | Shared by every binary; for now the help and version handling in `src/args.rs` |
| `crates/platform` | library `anonsurf-platform` | Changes to the operating system; the only crate that will run system commands |
| `crates/tor` | library `anonsurf-tor` | Tor as the backend |
| `crates/dataplane` | library `anonsurf-dataplane` | The utun data plane and the egress proxy |

Each binary has command-line tests in `tests/cli.rs` beside its `src/`.
