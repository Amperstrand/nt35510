# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.2] - 2026-12-21

The first release of the embedded-hal 1.0 line on crates.io. crates.io
has had 0.1.0 (the embedded-hal 0.2 line) since February; 0.2.0 and 0.2.1
were tagged and never published. `v0.2.1` (`49a372c`) is the commit the
Amperstrand board support packages pin, and it stays that: 0.2.2 is that
commit and the four after it, so a published version, its tag and its
content are one thing.

### Added

- `categories` and `keywords` for the crates.io listing
- `rust-version = "1.94.0"` declared, and checked in CI on that toolchain

### Changed

- `Default` on `Nt35510Config` is derived rather than written by hand

### CI

- A pre-publish gate on every push and pull request: tests, formatting,
  clippy, a `no_std` build for the Cortex-M4F target, docs, the MSRV, and
  `cargo publish --dry-run`
- A `Publish` workflow that publishes a tag on request, through crates.io's
  trusted publishing: no long-lived token (`docs/PUBLISHING.md`)

## [0.2.1] - 2026-05-08

### Added
- `Default` impls for `Mode`, `ColorMap`, `ColorFormat`, and `PanelTiming`
- `Debug`, `Clone`, `Copy`, `PartialEq`, and `Eq` derives for `Nt35510`
- Optional `defmt` feature with `defmt::Format` derives on public API types
- Public `is_initialized`, `sleep_out`, `soft_reset`, `set_inversion`, `set_display_on`, `set_display_off`, `read_brightness`, `read_id`, `get_scan_line`, and `PanelTiming::for_mode_dsi` APIs
- Rustdoc coverage for public items that previously lacked documentation

### Fixed
- README examples now match the current `probe()` signature and `init()` defaults

## [0.2.0] - 2026-04-12

### Added
- `memory_check()` diagnostic method for RAM verification
- Private `regs` module (register constants no longer re-exported)
- `Display` impl for `Error` type
- `init_rgb888()` convenience method
- `#[derive(Default)]` for `Nt35510Config`
- `#[must_use]` annotations
- Comprehensive README documentation

### Changed
- Init sequence aligned with hardware-verified BSP values
- 18 unit tests covering all public API surface

### Fixed
- Broken intra-doc link resolved

## [0.1.0] - 2026-02-27

### Added
- Initial release with RGB565 support
- `init_rgb565()` convenience method
- Basic DSI panel initialization
