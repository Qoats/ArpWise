# Changelog

All notable changes to ArpWise are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and the project adheres to [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- Contributor documentation: `CONTRIBUTING.md`, `CHANGELOG.md`, issue and
  pull request templates, `SECURITY.md`, `CODE_OF_CONDUCT.md`.

### Changed

- GUI source split into modules under `rust/bin/gui/` (state, theme, widgets,
  scan, actions, menu, table, map, side panel, dialogs, window).
- GUI: the splash screen was redesigned with the ArpWise icon, name, tagline,
  an indeterminate progress bar and the current Qoats wordmark. The About
  dialog shows the current Qoats wordmark on the dark brand background instead
  of the old illustrated logo.
- GUI: refreshed the main window with a softer monochrome palette, outlined
  surfaces, full-width metric cards, a responsive list header, compact device
  details with grouped actions, clearer empty states and label chips on the
  network map.
- Documentation: `cargo install arpwise` and the Scoop bucket are now
  documented in the README and on the website.
- Website: redesigned home and privacy pages with a shared layout, SVG icons,
  screenshot tabs, copy-to-clipboard install commands, a light/dark toggle
  (nothing stored in the browser) and the current Qoats wordmark. The FAQ
  documents the /20 scan limit, the gallery fits 320 px screens, and the
  privacy page mentions the GitHub API request used to show the latest release
  (last updated 2 January 2027).
- Scanning is limited to private networks of /20 or smaller (4094 hosts)
  instead of /16: large subnets took minutes on Windows and could silently
  miss hosts on Linux. Linux discovery now paces its probes in batches, and
  reverse DNS uses a bounded pool of 16 workers.
- CI runs tests on pushes to `main`, adds a `rustfmt` + `clippy -D warnings`
  job, and pins every GitHub Action to a commit SHA.
- MSRV is now documented as Rust 1.95 (`rust-version` in `Cargo.toml`).
- User-Agent strings use the crate version instead of the old `0.4`.

### Fixed

- Subnet scanning: interfaces with a non-contiguous netmask or a network
  larger than the supported size are no longer selected, and
  `Network::prefix` is private.
- GUI: the dialogs are drawn once per frame instead of twice.
- Device history: a first scan that finds nothing no longer prevents the next
  new device from being flagged as `NEW`.
- CSV export neutralises cells starting with `=`, `+`, `-`, `@`, tab or
  carriage return so spreadsheet programs do not interpret them as formulas.
- Wake-on-LAN and MAC parsing are strict: malformed addresses are rejected
  instead of having their non-hexadecimal characters silently stripped.
- IEEE OUI lookup now supports MA-M (28-bit) and MA-S (36-bit) assignments,
  with longest-prefix matching.
- Demo mode no longer reads, creates or writes any file in the real
  configuration folder (settings, labels, exports, vendor database, folder).
- Windows MSI: the per-machine Start menu shortcut uses an HKLM registry key
  path instead of HKCU.

## [0.5.2] - 2026-11-19

### Added

- npm, crates.io, Scoop and winget distribution.
- Checksums (`SHA256SUMS.txt`) attached to every GitHub release.

### Changed

- Website redesigned in French, with direct downloads from the page.
- Site wording made neutral and typography lightened.

## [0.5.1] - 2026-11-19

### Changed

- Interface switched to a pure black and white theme.
- Website and screenshots refreshed.

## [0.5.0] - 2026-11-18

### Added

- Rust rewrite with a shared library, a command line (`arpwise`) and a GUI
  (`arpwise-gui`) built on `eframe`/`egui`.
- Driver-free ARP discovery: `SendARP` on Windows, `/proc/net/arp` on Linux.
- Device history per subnet, new-device detection, offline devices.
- Manufacturer lookup from the IEEE OUI registry (downloaded on demand).
- Device type guess, network map, latency sparkline, automatic rescans.
- Wake-on-LAN, ping, traceroute and TCP port scan tools.
- Demo mode (`ARPWISE_DEMO=1`), README and GitHub Pages website.
- Build workflow for Windows (x64, x86, ARM64) and Linux (x64, x86, ARM64)
  with MSI, zip, deb and rpm packages.

### Changed

- Application renamed from NetScanPy to ArpWise; existing data is migrated
  automatically.
- Interface redesigned with rounded shapes, menus, a splash screen and many
  settings.

[Unreleased]: https://github.com/Qoats/ArpWise/compare/v0.5.2...HEAD
[0.5.2]: https://github.com/Qoats/ArpWise/compare/v0.5.1...v0.5.2
[0.5.1]: https://github.com/Qoats/ArpWise/compare/v0.5.0...v0.5.1
[0.5.0]: https://github.com/Qoats/ArpWise/releases/tag/v0.5.0
