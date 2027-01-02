# Contributing to ArpWise

Thanks for taking the time to help! Bug reports, fixes, documentation and
well-scoped features are all welcome.

By participating you agree to follow the [Code of Conduct](CODE_OF_CONDUCT.md).
Security issues should be reported privately as described in
[SECURITY.md](SECURITY.md), not in a public issue.

## Prerequisites

- A recent stable [Rust](https://rustup.rs) toolchain (edition 2024; Rust 1.95+
  is required by the current GUI dependencies, see `rust-version` in `Cargo.toml`).
- Windows: the MSVC build tools (Visual Studio "Desktop development with C++"
  workload). Linux: a C linker and the usual X11/Wayland/OpenGL development
  packages used by `eframe` (see the `depends`/`recommends` lists in
  `Cargo.toml`).
- No other tool is required to build or run the project. Packaging tools
  (`cargo-deb`, `cargo-generate-rpm`, WiX, Zig) are only needed for releases.

## Getting started

```bash
cargo build                 # debug build of the library, CLI and GUI
cargo run --bin arpwise -- --help
cargo run --bin arpwise-gui
cargo test --locked         # unit tests
```

Useful environment variables while developing:

| Variable | Effect |
|---|---|
| `ARPWISE_DEMO=1` | Open the GUI with made-up devices; no scan, no file written |
| `ARPWISE_DEBUG=1` | Print scan phase timings to stderr |
| `ARPWISE_TAB=settings\|network` | Debug builds only: open the GUI on that tab |
| `ARPWISE_DIALOG=about\|shortcuts\|tools\|wol` | Debug builds only: open that dialog |

The demo mode is the easiest way to work on the interface without touching a
real network. Only scan networks you own or are authorized to inspect.

## Project layout

| Path | Contents |
|---|---|
| `rust/lib.rs` | Library shared by the CLI and the GUI |
| `rust/network.rs` | CIDR parsing, subnet validation, local interface detection |
| `rust/scanner.rs` | ARP discovery (Windows `SendARP`, Linux `/proc/net/arp`), reverse DNS, vendor lookup |
| `rust/history.rs` | Per-subnet device history, new/offline detection |
| `rust/tools.rs` | Ping, traceroute, TCP port scan, Wake-on-LAN |
| `rust/vendors.rs` | IEEE OUI registry download and lookup |
| `rust/devicetype.rs` | Heuristic device type and gateway guess |
| `rust/netinfo.rs` | Public IP / geolocation (ipapi.co) |
| `rust/labels.rs`, `settings.rs`, `config.rs`, `export.rs` | Labels, settings, config folder, CSV/JSON export |
| `rust/bin/cli.rs` | Command line (`arpwise`) |
| `rust/bin/gui/main.rs` | GUI crate root: modules, `eframe::App` glue, `main` |
| `rust/bin/gui/` | GUI modules: `state`, `theme`, `widgets`, `scan`, `actions`, `menu`, `table`, `map`, `side_panel`, `dialogs`, `window` |
| `docs/` | GitHub Pages website (French) |
| `packaging/`, `npm/`, `bucket/` | Installers and distribution manifests |
| `.github/workflows/build.yml` | CI: tests, builds, release, publications |

## Before opening a pull request

Run these locally and make sure they pass:

```bash
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test --locked
```

Then:

1. Keep the change focused; split unrelated work into separate pull requests.
2. Add or update tests when you change parsing, history, network or pure GUI
   logic.
3. Add a line under `## [Unreleased]` in [CHANGELOG.md](CHANGELOG.md).
4. Describe what you tested (OS, command, scenario) in the pull request.

CI runs the test suite on Windows and Linux for every pull request. The
release, packaging, manifest and publication jobs only run on version tags.

## Code guidelines

- Code, comments and commit messages are in English. User-facing GUI strings
  are currently in French; there is no translation framework yet, so keep new
  strings short and consistent with the existing ones.
- Keep `unsafe` out of new code. The only existing `unsafe` block is the
  `SendARP` call in `rust/scanner.rs`; any new one needs a `SAFETY:` comment
  explaining why it is sound.
- The program must keep working without administrator rights or extra drivers.
- Network access stays opt-in: only contact `ipapi.co`, the IEEE OUI registry
  or the configured server when the user explicitly asks for it. Do not add
  telemetry, and update `docs/confidentialite.html` if a new outbound
  connection is introduced.
- The interface stays pure black and white, with no outlines or shadows; use
  the helpers in `rust/bin/gui/theme.rs` instead of hard-coded colours.
- New dependencies should be justified in the pull request; prefer the
  standard library or crates already in `Cargo.lock`.

## Releases (maintainers only)

Releases are cut by the maintainer from a version tag:

1. Bump `version` in `Cargo.toml` (and `Cargo.lock`), move the `Unreleased`
   entries of `CHANGELOG.md` under the new version.
2. Push a tag `vX.Y.Z` that matches the `Cargo.toml` version. The `release`
   job builds Windows (x64, x86, ARM64) and Linux (x64, x86, ARM64) packages,
   publishes the GitHub release with `SHA256SUMS.txt`, then regenerates the
   Scoop, winget and website download entries.
3. npm and crates.io publication happens in the same workflow when the
   `NPM_TOKEN` and `CARGO_REGISTRY_TOKEN` secrets are configured. These
   secrets are only available to tag builds, never to pull requests.

Do not edit the generated manifests (`bucket/`, `packaging/winget/`, download
links in `docs/index.html`) by hand: `packaging/update_manifests.py` owns them.
