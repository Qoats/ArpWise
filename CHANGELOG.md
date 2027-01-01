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
- GUI: the splash screen and the About dialog now show the current Qoats
  wordmark on the dark brand background instead of the old illustrated logo.
- Documentation: `cargo install arpwise` and the Scoop bucket are now
  documented in the README and on the website.

### Fixed

- Subnet scanning: interfaces with a non-contiguous netmask or a network
  larger than /16 are no longer selected, and `Network::prefix` is private.
- Splash screen: smaller loading dots.
- GUI: the dialogs are drawn once per frame instead of twice.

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
