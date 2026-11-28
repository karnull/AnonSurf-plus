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

The workspace builds three binaries: `anonsurf`, the command line; `anonsurfd`, the root daemon; and `surfer`, the data plane. Only their help and version work so far.

```bash
$ ./target/debug/anonsurf --help
$ ./target/debug/anonsurf --version
```

`--version` prints the version the Makefile compiles in: the one CI is releasing, or `git describe --tags` for a local build, or `0.0.0` with no tags or no git. The crates have no version of their own, so a plain `cargo build` also reports `0.0.0`.



## Testing

### Run all tests

```bash
$ make test
```

Runs clippy with warnings as errors, then the unit tests and each binary's command-line tests in `crates/*/tests/cli.rs`, across the whole workspace.

### Formatting

```bash
$ make format           # format in place
$ make format-dry-run   # list files that need formatting
```



## Documentation

* [Architecture](docs/architecture.md): design of the macOS port, its costs, and the checks still to run
* [Project Structure](docs/project_structure.md): repository layout and module responsibilities




## Release

`make release` builds every binary for each release target, writing `dist/<binary>-<target>`. The only target for now is macOS-apple-silicon; the Linux targets are commented out in `RELEASE_TARGETS` in the `Makefile` until the Linux port is scoped.

`scripts/release.sh` builds Apple targets with plain cargo, and only on a Mac, because cross-compiling cannot link Apple frameworks; on any other host it skips them and leaves `dist/` empty. Other targets are cross-compiled with cargo-zigbuild, and Linux builds link musl statically.

CI checks every pull request in the dev container on Linux and natively on a macOS runner, and releases take their macOS binaries from the macOS runner.



## Copier Update

The project uses [Copier](https://copier.readthedocs.io/en/stable/) to manage its template. When the template is updated, the project can be easily brought up to date by running the following command from the project root:

```bash
$ copier update --defaults --answers-file .copier-rs-answers.yml
```
When the `--defaults` option is used, copier update skips all previously answered questions and prompts only for newly introduced ones.
