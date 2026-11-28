# Architecture

This document records the design for the macOS port of AnonSurf: what the
backend can do, how AnonSurf behaves, how that maps onto macOS, and how the code
is laid out so it can grow beyond AnonSurf. Nothing here has been built or
tested on macOS yet. Every security property below is a design goal until the
checks in [Verification before release](#verification-before-release) have been
run.

## Scope

* macOS only, command line only. No GUI or TUI.
* The command surface follows AnonSurf 6. The internals are different.
* Linux release targets are disabled for now. The platform layer keeps room for
  a Linux backend later.

## Tor as the backend

The backend is little-t tor (the C implementation, version 0.4.9.17 at the time
of writing), installed from Homebrew. The findings below come from reading the
0.4.9.17 source, not from a build.

Works on macOS without changes:

* `SocksPort`, `DNSPort`
* `ControlPort` with `CookieAuthentication`: `SIGNAL NEWNYM`,
  `GETINFO status/bootstrap-phase`
* `VirtualAddrNetwork` and `AutomapHostsOnResolve`
* Bridges, with pluggable transports (lyrebird, snowflake) installed separately
* `Socks5Proxy`, which sends all of tor's own OR connections through a proxy.
  Directory fetches use OR connections too, so this covers all of tor's
  traffic (tor manual, `TCPProxy` entry).

Does not work from a stock macOS build:

* `TransPort`. `configure.ac` enables transparent proxy support only when
  `net/pfvar.h` is present, and Apple's SDK does not ship it, so tor rejects
  the option with "TransPort is disabled in this build." Supplying the header
  from the XNU sources is not enough either. Apple's `struct pfioc_natlook`
  uses `union pf_state_xport` fields, while tor's `destination_from_pf()` in
  `src/core/or/connection_edge.c` expects `sport`, `dport` and `rdport`.

The design below never uses `TransPort`. Tor is used only as a SOCKS proxy with
a control port, which a stock Homebrew build provides.

## AnonSurf 6, for reference

AnonSurf 6 is written in Go with cobra. Its commands:

| Command | Behaviour |
|---|---|
| `start [-k]` | Route all traffic through Tor. `-k` runs SafeKill first. |
| `stop [-k]` | Restore the network as it was before `start`. |
| `restart [-k]` | Stop and start. |
| `status [--json] [-n]` | Show AnonSurf, Tor and DNS state. `-n` opens nyx. |
| `changeid` | `SIGNAL NEWNYM` on the control port: new circuits for new connections. |
| `ip [--json]` | Query `https://check.torproject.org/api/ip`. |
| `monitor` | Open nyx. |
| `boot enable\|disable\|status` | Start at boot. |

Global flags: `--verbose`, `-h/--help`, `-v/--version`.

`start` records the existing state before each change and arms a rollback for
it. A failed start unwinds the changes in reverse. `stop` restores in reverse,
and a boot-time unit restores state after a crash. The firewall exempts tor's
own user and DHCP, sends DNS to tor, sends all new TCP to tor and rejects
everything else.

AnonSurf also exempts the private ranges `10.0.0.0/8`, `172.16.0.0/12` and
`192.168.0.0/16`, so LAN traffic bypasses Tor. In this port that exemption is
an explicit configuration option, off by default.

## How it works on macOS

```
app ──> routes 0/1, 128/1 ──> utunN ──> tun2proxy (surfer)
                                          ├─ TCP ──> tor SocksPort
                                          ├─ DNS ──> virtual DNS, name passed to tor
                                          └─ other UDP, IPv6 ──> dropped

tor ──Socks5Proxy──> egress (surfer) ──IP_BOUND_IF──> physical interface ──> guard
```

### Processes

| Process | Runs as | Job |
|---|---|---|
| `anonsurf` | the user | CLI. Talks to the daemon over a root-owned Unix socket. |
| `anonsurfd` | root, under launchd | Makes every change to the machine, records it, restores it. Recovers after a crash or reboot. Watches the other two processes. |
| `surfer` | `_anonsurf` | Data plane: holds the utun descriptor, runs tun2proxy and the egress proxy. |
| `tor` | `_anonsurf` | The Homebrew binary, started directly as `_anonsurf`, never as root. |

`_anonsurf` is a dedicated system user created with `dscl`.

### Start, step by step

Each step records what was there before it changes anything. The record is
written to disk and synced first, so `stop` and boot recovery can undo
exactly what was done.

1. Check that the tor binary matches the hash recorded at install. Refuse to
   start on a mismatch.
2. Check for other VPNs or network extensions that claim the default route.
   Refuse to start if one is active.
3. Load the pf anchor and enable pf with a reference token (`pfctl -E`).
4. Create the utun interface.
5. Add the routes `0.0.0.0/1` and `128.0.0.0/1`, plus the IPv6 equivalents,
   through the utun.
6. Record the DNS servers of every network service, then point each one at the
   virtual DNS address inside the utun subnet, using `networksetup`.
7. Start `surfer` and then `tor`, and wait for tor to bootstrap.

`stop` runs the same steps in reverse, restoring each from the record.

### Traffic path

* Apps send traffic as usual. The two `/1` routes are more specific than the
  default route, so all traffic goes into the utun without the default route
  being touched.
* tun2proxy, running in `surfer`, terminates each TCP connection in user space
  and opens a SOCKS5 connection to tor for the original destination.
* DNS uses tun2proxy's virtual DNS. A lookup gets a placeholder address, and the
  hostname is passed to tor in the SOCKS request, so names are resolved at the
  exit and never on the machine. `.onion` names work the same way.
* UDP other than DNS is dropped, because tor cannot carry it. Browsers fall back
  from QUIC to TCP. IPv6 is dropped.

### Tor's own traffic

Tor connects to its guards by IP address. Without special handling those
connections would also follow the `/1` routes into the utun and loop back into
tor. Instead:

* tor is configured with `Socks5Proxy` pointing at a small egress proxy in
  `surfer`.
* The egress proxy pins its sockets to the current physical interface with
  `IP_BOUND_IF`, so they leave directly whatever the routing table says.
* A routing-socket (`PF_ROUTE`) watcher moves the egress to the new interface
  when the network changes.
* Pluggable transports receive the same proxy through `TOR_PT_PROXY`.

### Failing closed

The pf anchor blocks all outbound traffic on physical interfaces except sockets
owned by `_anonsurf` and DHCP, and it blocks all outbound IPv6. Directly
connected subnet routes are more specific than the `/1` routes, so LAN traffic
skips the utun and is stopped only by this rule. If `surfer` dies, the utun and
its routes disappear and traffic falls back to the physical interface, where pf
stops it. The machine goes offline rather than leaking.

The daemon works only in its own anchor. It never flushes the main ruleset or
Apple's anchors.

### Known costs

* **Homebrew's prefix is writable by the user.** A replaced `tor` binary would
  run as `_anonsurf`, which pf allows out directly. The daemon records the
  binary's hash at install and `boot enable`, and refuses to start if it
  changes.
* **Snowflake.** Its WebRTC side uses UDP and may not honour `TOR_PT_PROXY`.
  It is allowed only behind an explicit option, and every start with it
  enabled prints a warning that its traffic may bypass the corridor.
* **Other VPNs.** A utun with `/1` routes conflicts with VPN clients and
  network extensions that do the same. AnonSurf detects them and refuses to
  start, rather than fighting over routes.
* **Per-app policy.** Packets in a utun carry no process identity, so per-app
  rules cannot be applied at this layer. They would need pf `user` rules on the
  physical side or a network extension.
* **tun2proxy has to be audited** before anything relies on it: that UDP is
  dropped rather than sent direct when disabled; how it handles IPv6; that it
  never resolves names locally in virtual DNS mode; and whether it touches
  routes itself.
* **What Tor does not hide.** Tor hides the route, not what programs say. It
  does not make a browser anonymous or stop an app from logging in as its
  owner.

## Commands

| Command | Notes |
|---|---|
| `start [-k]`, `stop [-k]`, `restart [-k]` | `-k` lists the apps it would quit and asks before quitting any. No cache wiping in the first version. |
| `status [--json] [-n]` | `-n` opens nyx if installed. |
| `changeid` | Alias `change`, hidden. |
| `ip [--json]` | Alias `myip`, hidden. Queries over tor's SOCKS port. |
| `monitor` | nyx, if installed. |
| `boot enable\|disable\|status` | A LaunchDaemon in `/Library/LaunchDaemons`. |

Global flags: `--verbose`, `-h/--help`, `-v/--version`.

## Code layout

The code becomes a Cargo workspace with three binaries:

```
Cargo.toml          workspace
crates/
  core/             Step trait, engine, journal, profiles, config, Corridor trait, IPC types
  platform/         Platform trait and the macOS implementation
  tor/              Corridor implementation for little-t tor
  dataplane/        tun2proxy wiring, egress proxy, route watcher
  anonsurf/         binary: the CLI
  anonsurfd/        binary: the root daemon
  surfer/           binary: the data plane
```

| Crate | Responsibility |
|---|---|
| `core` | `Step`: one reversible change, with capture, apply, restore and check. The engine runs a profile's steps in order and rolls back in reverse. The journal is kept in `/var/db/anonsurf` and synced before each change. Config lives in `/etc/anonsurf`. Also the IPC message types. |
| `platform` | The only crate that runs system commands: `networksetup`, `pfctl`, `route`, `launchctl`, `dscl`. Commands are built as argument lists, never shell strings, and every interface name, port and path is validated first. |
| `tor` | Renders the torrc, starts tor as `_anonsurf`, checks the binary hash, and runs the control-port client (bootstrap status, NEWNYM). |
| `dataplane` | tun2proxy configuration, the egress SOCKS5 proxy with `IP_BOUND_IF`, and the route watcher. |
| `anonsurf` | Command-line parsing, output (including `--json`), and the IPC client. |
| `anonsurfd` | IPC server, profile runs, boot recovery, and the watchdog. |
| `surfer` | Starts the data plane with the utun descriptor passed in by the daemon. |

### Extending it

| To add | Add |
|---|---|
| A new change to the machine (MAC or hostname randomisation, for example) | A `Step`, listed in a profile. Rollback and recovery come with the journal. |
| A new mode ("kill switch only", "SOCKS only") | A profile. |
| A new anonymity backend (Arti, for example) | A `Corridor`. The data plane needs only a SOCKS address. |
| A new command (`verify`, `bridges`) | A module in `anonsurf`, plus an IPC method if it needs root. |
| A new operating system | A `Platform` implementation. |

## Build and release

macOS binaries are built on a macOS CI runner with plain cargo, which also runs
clippy and the tests against the macOS-only code. Cross-compiling from Linux
needs zig, because cargo on Linux has no Mach-O linker or `libSystem`. Zig
cannot link Apple frameworks, and Linux CI could only type-check the macOS
code.

The workspace and the extra binaries change files that come from the project
template (`Cargo.toml`, `Makefile`, `scripts/release.sh`, the CI workflow), so
`copier update` will report conflicts in them.

## Verification before release

None of the following has been run yet. Until each passes on a real Mac, the
documentation must not claim the property it covers.

* `pfctl -a <anchor> -sr` shows exactly the intended rules, and the main
  ruleset and Apple's anchors are unchanged.
* `tcpdump` on every physical interface during `start` and normal use shows
  only traffic from `_anonsurf` to guards or bridges, and DHCP.
* Killing `surfer` and `tor` mid-session stops traffic, with nothing reaching
  the physical interfaces apart from tor's own reconnection attempts.
* `stop` restores DNS on every network service, the routes, pf's enabled state
  and the ruleset exactly, including after a crash or a reboot during a session.
* System daemons (mDNSResponder, Apple push, iCloud Private Relay) follow the
  routes or are blocked.
* `IP_BOUND_IF` keeps the egress on the physical interface on macOS 15 and 26.
* Replacing the Homebrew tor binary makes `start` refuse.
* A packet capture with snowflake enabled shows whether its UDP bypasses the
  corridor. The warning text follows the result.
