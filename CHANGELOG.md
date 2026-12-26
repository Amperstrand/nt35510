# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### CI

- **The sample's host test runs in CI** (`Example host test`): each of its
  screens drawn on the host into a panel the size of the real one, failing on
  a pixel outside it. It was in no pipeline; its first title did not fit the
  panel, and only a camera saw it.

### Documented

- **`docs/HARDWARE-EVIDENCE.md`: what the board showed, and where the records are.**
  Reads with a picture up: 1 of 1, 10 of 10 and 120 of 120 answered; spaced, the
  picture not moved; back to back, torn on 2026-12-25 (42 photographs) and on the
  26th too (a recording: eight tears, one to a round, the time of the round's
  reads; the afternoon's eleven photographs were taken after the reads had ended)
  — the package's #15. The panel's register
  answers, the address window `0..479` by `0..799`. A board's facts live once, in
  the board package; this is the crate's index of them.
- **Landscape is no longer said to be never seen.** It drew nothing until the
  board package timed the stream with the portrait's porches and gave the panel
  its long axis as columns; so timed, the landscape cards were photographed whole
  on 2026-12-26 (#3). It stays experimental here until what a host must time is
  this crate's to say.

### Changed

- **The sample pins the board support package and `hil-screens` at a release**,
  `v0.4.0` (`371468c`), where the screens (embassy-stm32f469i-disco#46) and
  the read fix (#48) have been since `v0.3.0`. It was pinned to their
  integration branch. The sample builds for the board against it.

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
- A board sample, `examples/stm32f469i-disco`: a tour of each public
  call on the STM32F469I-DISCO, each with something to see, and its screens
  checked on the host for fit

### Documented

- **The read functions say what they need of a host in video mode.** A read
  is a bus turn-around in the video stream; on the STM32F469I-DISCO it left
  the panel reading the stream a byte or two off — every line displaced,
  the colours rotated — until the board package stopped and started its DSI
  host after each read (embassy-stm32f469i-disco#48). Seen with a camera on
  the panel on 2026-12-21; the crate cannot know a host, so it says.
- **The note on the STM32F469I-DISCO no longer says reads fail there.** It
  said both Amperstrand board packages record it, so `probe()` answers
  `Err(DsiRead)`. What a read does is the host's: through
  `embassy-stm32f469i-disco` the panel is detected **by a read** under
  `BoardHint::Auto` (the package's `hw_diag` asserts it, 2026-12-23). The note
  points at the package's record — a board's facts live once, in the board
  package — and says only what the crate needs of a host.
- **`Mode::Landscape` is experimental** ([#3]). It was published here as
  untested. On 2026-12-23 it was brought up on the board — the panel detected
  by a read, a frame rendered — and never seen: no photograph of a landscape
  picture exists. The docs say that now, where they said nothing.
- **`docs/PUBLISHING.md` has the step it lacked**: nothing is dispatched until
  the tag's commit has passed a device gate, recorded on the crate's publish
  issue; until then the tag is provisional. (0.2.2 is the first release held
  to it.)

[#3]: https://github.com/Amperstrand/nt35510/issues/3

### Fixed

A release review of 2026-12-21 (the first release of this line on crates.io):

- **Waking did not bring back what sleep dropped.** `sleep_out()` set the
  driver to "initialized", although `sleep_in()` — and a software reset —
  leave the panel at its defaults; the natural `sleep_in(); sleep_out();`
  then made the next `init…` a silent no-op on an unconfigured panel.
  `sleep_out()` configures nothing now and says so; `is_initialized()`
  stays `false` until an `init…` has run.
- **Parameterless DCS commands carried a parameter byte.** `SLPOUT`,
  `DISPON`, `DISPOFF`, `SLPIN`, `SWRESET`, `RAMWR`, `INVON`, `INVOFF` and
  `TEOFF` went out as one-parameter writes with a zero attached; they are
  the DCS short write with no parameter now (data type `0x05`). Panels
  tolerated the old form — it ran on hardware for a year — but it was not
  the DCS form.
- `memory_check()`'s documentation claimed to verify what it read back; it
  does not compare, and the documentation and a test now say so.
- `Error` implements `core::error::Error`.

### Changed

- **Licence: `MIT OR Apache-2.0`** from this version — the ecosystem's own
  (embassy, the board support package built on this crate), an explicit
  patent grant and a retained notice, either licence sufficing. The
  published 0.1.0 was and stays **0BSD** (its text is kept as
  `LICENSE-0BSD.txt`): 0BSD imposes no condition, so everything already
  built on 0.1.0 is unaffected.
- `Default` on `Nt35510Config` is derived rather than written by hand
- `rust-version` is **1.81.0**, measured: the crate builds, tests and
  builds for `no_std` on that toolchain. (1.94.0 was declared before —
  the toolchain of the day, not a floor the code has.)
- The crate forbids `unsafe` and warns on an undocumented public item, which
  the gate's `clippy -D warnings` makes a rule.

### CI

- **The README's code blocks are doctests** ([#2]). `[lib] doctest` was `false`,
  so nothing compiled the README's examples; they had rotted once before and
  were fixed by hand. Now `cargo test` compiles them against the crate's API
  (the two that show fragments carry their context in hidden lines). One
  block that was bare — the frame-rate arithmetic — is `text`, as it always
  should have been read.

**And it found one, the moment it ran:** the README called
  `enable_te_output(dsi, 0)`; the method is `enable_te_output(on_line, dsi)` —
  the arguments were swapped, and the example did not compile.

[#2]: https://github.com/Amperstrand/nt35510/issues/2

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
