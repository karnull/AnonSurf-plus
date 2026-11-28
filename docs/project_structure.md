# Anonsurf+ Structure

## Overview

Anonsurf+ routes all of a Mac's traffic through Tor, following the commands of
Parrot's AnonSurf. The repository is currently the project template: a single
binary that only answers `--help` and `--version`. The planned design, including
the move to a Cargo workspace, is in [architecture.md](architecture.md).

## Top-Level Layout

| Path | Contents |
|---|---|
| `src/` | Source of the `anonsurf` binary |
| `tests/` | Command-line tests run against the built binary |
| `docs/` | Design and structure documentation |
| `scripts/release.sh` | Builds one binary per release target into `dist/` |
| `Makefile` | Build, format, test and release tasks, as run by CI |
| `Dockerfile`, `.devcontainer/` | The build container CI runs in |
| `.github/workflows/ci.yml` | CI: format check, build, test, release |

## Source Files

| File | Responsibility |
|---|---|
| `src/main.rs` | Reads the command line, prints help or the version, and otherwise runs the program |
| `tests/cli.rs` | Checks the built binary's help, version and unknown-option handling |
