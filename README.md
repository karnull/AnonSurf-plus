# Anonsurf+

AnonSurf ported for non-ParrotOS environments

Anonsurf+ is a port of Parrot OS's AnonSurf to macOS. It routes all of the machine's traffic through Tor while active, blocks traffic that cannot go through Tor, and restores the previous network settings when stopped. It is command line only, and follows AnonSurf's commands: `start`, `stop`, `restart`, `status`, `changeid`, `ip`, `monitor` and `boot`.

It is not built yet. The design is in [docs/architecture.md](docs/architecture.md). Tor hides the route traffic takes, not what programs on the machine send; it does not make a browser anonymous on its own.


[![Copier](https://img.shields.io/endpoint?url=https://raw.githubusercontent.com/copier-org/copier/master/img/badge/badge-grayscale-inverted-border-orange.json)](https://github.com/karshosphere/template-rs)

## Setup

### Requirements

* macOS
* Tor from Homebrew (`brew install tor`); lyrebird or snowflake for bridges

### Build

```bash
$ make build
```

### Run

```bash
$ ./target/debug/anonsurf --help
$ ./target/debug/anonsurf --version
```

`--version` prints the version the Makefile compiles in: the one CI is releasing, or `git describe --tags` for a local build, or `0.0.0` with no tags or no git. `Cargo.toml` has no version of its own, so a plain `cargo build` also reports `0.0.0`.



## Testing

### Run all tests

```bash
$ make test
```

Runs clippy with warnings as errors, then the unit tests in `src/` and the command-line tests in `tests/cli.rs`.

### Formatting

```bash
$ make format           # format in place
$ make format-dry-run   # list files that need formatting
```



## Documentation

* [Architecture](docs/architecture.md): design of the macOS port, its costs, and the checks still to run
* [Project Structure](docs/project_structure.md): repository layout and module responsibilities




## Release

`make release` builds the project for each release target chosen when it was generated (linux-arm32, linux-arm64, linux-x86, linux-x64, macOS-apple-silicon), writing one binary per target into `dist/`. With no targets, `dist/` is left empty.

The targets are set in the `Makefile`, in `RELEASE_TARGETS`, and cross-compiled with cargo-zigbuild by `scripts/release.sh`. Linux builds link musl statically.



## Copier Update

The project uses [Copier](https://copier.readthedocs.io/en/stable/) to manage its template. When the template is updated, the project can be easily brought up to date by running the following command from the project root:

```bash
$ copier update --defaults --answers-file .copier-rs-answers.yml
```
When the `--defaults` option is used, copier update skips all previously answered questions and prompts only for newly introduced ones.
