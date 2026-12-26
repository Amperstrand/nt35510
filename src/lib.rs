#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! Standalone `no_std` driver for NT35510 DSI LCD controller panels.
//!
//! Tested on STM32F469I-DISCO (B08 revision, Frida 3K138 panel).
//! API mirrors [`otm8009a`](https://crates.io/crates/otm8009a) for BSP-level
//! compatibility — both drivers expose `Mode`, `ColorMap`, and similar config
//! structs so the BSP can treat them uniformly.
//!
//! # Orientation
//!
//! - **Portrait** (480x800): default, tested on hardware — on 2026-12-23 through
//!   both Amperstrand board packages for the STM32F469I-DISCO.
//! - **Landscape** (800x480): uses MADCTL MX|MV rotation. **Experimental.**
//!   Brought up on that board on 2026-12-23 — the panel detected by a read, a
//!   frame rendered — and it drew nothing until the board package timed the
//!   stream with the portrait's porches and gave the panel its long axis as
//!   columns. So timed, it was photographed on 2026-12-26: the landscape cards
//!   whole, the panel reading its window back as `0..799` by `0..479`
//!   ([#3](https://github.com/Amperstrand/nt35510/issues/3);
//!   `docs/HARDWARE-EVIDENCE.md`). What a host must time is the portrait's
//!   porches in both orientations.
//!
//! # Color mapping
//!
//! - **Rgb**: default (red channel first).
//! - **Bgr**: sets MADCTL bit 3, swaps red/blue channels.
//!
//! # Brightness
//!
//! Controlled via `WRDISBV` (0x00–0xFF) and `WRCTRLD` (backlight on/off).
//! `WRCABC` enables content-adaptive brightness.
//!
//! # Tearing Effect (TE)
//!
//! NT35510 supports TE output on the TE pin. Enable via [`Nt35510::enable_te_output`]
//! after init to get a hardware VBlank signal for synchronized buffer swaps.
//!
//! # On the STM32F469I-DISCO
//!
//! What a read does on that board is the board support package's to say, not
//! this crate's: it depends on the host under the crate — a read is a bus
//! turn-around in the video stream, and it needs a host that re-synchronises
//! the link after it (see [`Nt35510::read_id`]). `embassy-stm32f469i-disco`
//! keeps the record (`AGENTS.md`, "DSI Probe Reads"): with its host,
//! [`Nt35510::probe`] answers under its `BoardHint::Auto` — the package's
//! `hw_diag` asserts it, from `v0.4.0`. Where a host does not read in video
//! mode, [`probe`](Nt35510::probe) answers `Err(Error::DsiRead)` and
//! [`memory_check`](Nt35510::memory_check) cannot pass. A board's facts live
//! once, in the board package. Initialization performs no read: `init…` never
//! needs a probe.
//!
//! # Sleep and reset
//!
//! Entering sleep (`SLPIN`) or a software reset returns the panel to its
//! defaults; the driver forgets its configuration then, and the next `init…`
//! runs the whole sequence again. Waking (`SLPOUT`) alone configures nothing:
//! [`is_initialized`](Nt35510::is_initialized) stays `false` after it, and an
//! `init…` call is never skipped until the panel really has been configured.

/// The README's code blocks are doctests: `cargo test` compiles them against
/// this crate's API, so the README cannot rot silently. It did once — the
/// examples stopped matching `probe()` and `init()` and nothing noticed
/// ([#2](https://github.com/Amperstrand/nt35510/issues/2)). Rendered nowhere;
/// it exists only for `rustdoc --test`.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
pub struct ReadmeDoctests;

mod regs;

pub use regs::*;

use embedded_display_controller::dsi::{DsiHostCtrlIo, DsiReadCommand, DsiWriteCommand};
use embedded_hal::delay::DelayNs;

/// Panel physical width in pixels (portrait orientation).
pub const PANEL_WIDTH: u16 = 480;
/// Panel physical height in pixels (portrait orientation).
pub const PANEL_HEIGHT: u16 = 800;

/// Errors that can occur during display initialization and operations.
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// A DSI read transaction failed.
    DsiRead,
    /// A DSI write transaction failed.
    DsiWrite,
    /// The panel responded, but with an unexpected ID value.
    ProbeMismatch(u8),
    /// The configured display dimensions were zero.
    InvalidDimensions,
}

impl core::error::Error for Error {}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Error::DsiRead => write!(f, "DSI read failed"),
            Error::DsiWrite => write!(f, "DSI write failed"),
            Error::ProbeMismatch(id) => {
                write!(f, "probe mismatch: expected NT35510, got 0x{id:02X}")
            }
            Error::InvalidDimensions => write!(f, "display dimensions must be non-zero"),
        }
    }
}

/// Display orientation. Matches [`otm8009a::Mode`](https://docs.rs/otm8009a/latest/otm8009a/enum.Mode.html).
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Mode {
    /// Portrait orientation (480x800). Tested on STM32F469I-DISCO, through
    /// both Amperstrand board packages (2026-12-23).
    #[default]
    Portrait,
    /// Landscape orientation (800x480). **Experimental.** It drew nothing until
    /// the board package timed the stream with the portrait's porches and set the
    /// window `0..799` by `0..479`; so timed, it was photographed on the
    /// STM32F469I-DISCO on 2026-12-26, the cards whole
    /// ([#3](https://github.com/Amperstrand/nt35510/issues/3);
    /// `docs/HARDWARE-EVIDENCE.md`).
    Landscape,
}

/// Color channel ordering. Matches [`otm8009a::ColorMap`](https://docs.rs/otm8009a/latest/otm8009a/enum.ColorMap.html).
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ColorMap {
    /// RGB order (default).
    #[default]
    Rgb,
    /// BGR order (swaps red and blue channels via MADCTL bit 3).
    Bgr,
}

/// Pixel format for the DSI video stream.
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ColorFormat {
    /// 16-bit RGB565. Tested on STM32F469I-DISCO.
    Rgb565,
    /// 24-bit RGB888. Tested on STM32F469I-DISCO.
    #[default]
    Rgb888,
}

/// Panel timing parameters for LTDC configuration.
///
/// These values define the blanking intervals and sync pulse widths
/// used by the LTDC peripheral to generate the pixel clock and
/// timing signals for the NT35510 panel.
///
/// The "standard" timing values come from the ST BSP reference code
/// for the Frida 3K138 panel on STM32F469I-DISCO.
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PanelTiming {
    /// Horizontal sync pulse width (in pixel clocks).
    pub h_sync: u16,
    /// Horizontal back porch (in pixel clocks).
    pub h_back_porch: u16,
    /// Horizontal front porch (in pixel clocks).
    pub h_front_porch: u16,
    /// Vertical sync pulse width (in lines).
    pub v_sync: u16,
    /// Vertical back porch (in lines).
    pub v_back_porch: u16,
    /// Vertical front porch (in lines).
    pub v_front_porch: u16,
    /// Target frame rate in Hz.
    pub frame_rate: u16,
}

impl PanelTiming {
    /// Standard timing for portrait orientation (ST BSP reference).
    ///
    /// Produces ~27MHz pixel clock on STM32F469I-DISCO.
    /// Used by the sync BSP (`stm32f469i-disc`).
    pub const STANDARD_PORTRAIT: Self = Self {
        h_sync: 2,
        h_back_porch: 34,
        h_front_porch: 34,
        v_sync: 1,
        v_back_porch: 15,
        v_front_porch: 16,
        frame_rate: 60,
    };

    /// Standard timing for landscape orientation (ST BSP reference).
    pub const STANDARD_LANDSCAPE: Self = Self {
        h_sync: 1,
        h_back_porch: 15,
        h_front_porch: 16,
        v_sync: 2,
        v_back_porch: 34,
        v_front_porch: 34,
        frame_rate: 60,
    };

    /// Timing for portrait orientation with correct NT35510 DSI vertical blanking.
    ///
    /// V_SYNC=120, V_BP=150, V_FP=150 are the authoritative values from:
    /// - STMicroelectronics NT35510 component header (NT35510_480X800_VSYNC/VBP/VFP)
    /// - ST BSP stm32469i_discovery_lcd.c (reference C implementation, pixel clock 27429 kHz)
    /// - embassy-stm32f469i-disco display.rs (known-working async BSP)
    /// - diybitcoinhardware/f469-disco (Specter DIY reference)
    ///
    /// `STANDARD_PORTRAIT` uses V_SYNC=1, V_BP=15, V_FP=16 which are insufficient for
    /// DSI video mode — LTDC starts emitting active pixels before the panel's vertical
    /// active window opens, causing the top rows to be cropped.
    ///
    /// Frame rate at 27,429 kHz pixel clock:
    ///   total_v = 800 + 120 + 150 + 150 = 1220 lines
    ///   total_h = 480 + 2 + 34 + 34 = 550 pixels
    ///   fps = 27_429_000 / (1220 * 550) ≈ 40.9 Hz
    pub const PORTRAIT_DSI: Self = Self {
        h_sync: 2,
        h_back_porch: 34,
        h_front_porch: 34,
        v_sync: 120,
        v_back_porch: 150,
        v_front_porch: 150,
        frame_rate: 41,
    };

    /// Get the standard timing for the given orientation.
    pub const fn for_mode(mode: Mode) -> Self {
        match mode {
            Mode::Portrait => Self::STANDARD_PORTRAIT,
            Mode::Landscape => Self::STANDARD_LANDSCAPE,
        }
    }

    /// Get the recommended timing for DSI video mode for the given orientation.
    pub const fn for_mode_dsi(mode: Mode) -> Self {
        match mode {
            Mode::Portrait => Self::PORTRAIT_DSI,
            Mode::Landscape => Self::STANDARD_LANDSCAPE,
        }
    }
}

impl Default for PanelTiming {
    fn default() -> Self {
        Self::STANDARD_PORTRAIT
    }
}

/// Configuration for the NT35510 panel.
///
/// Default values match the STM32F469I-DISCO board configuration
/// (portrait mode, RGB, RGB888, 480x800).
///
/// Mirrors [`otm8009a::Otm8009AConfig`](https://docs.rs/otm8009a/latest/otm8009a/struct.Otm8009AConfig.html)
/// for BSP compatibility, minus `frame_rate` (NT35510 frame rate is set via LTDC timing,
/// not the panel, unlike OTM8009A).
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Nt35510Config {
    /// Display orientation.
    pub mode: Mode,
    /// Color channel ordering.
    pub color_map: ColorMap,
    /// Pixel format for DSI video stream.
    pub color_format: ColorFormat,
    /// Display width in pixels (before rotation).
    pub cols: u16,
    /// Display height in pixels (before rotation).
    pub rows: u16,
}

impl Default for Nt35510Config {
    fn default() -> Self {
        Self {
            mode: Mode::Portrait,
            color_map: ColorMap::Rgb,
            color_format: ColorFormat::Rgb888,
            cols: PANEL_WIDTH,
            rows: PANEL_HEIGHT,
        }
    }
}

/// Driver for the NT35510 DSI LCD controller panel.
///
/// Create a new instance via [`Nt35510::new()`] or [`Nt35510::default()`],
/// then initialize via [`init()`](Nt35510::init) or [`init_with_config()`](Nt35510::init_with_config).
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Nt35510 {
    initialized: bool,
}

impl Default for Nt35510 {
    fn default() -> Self {
        Self::new()
    }
}

impl Nt35510 {
    /// Create a new uninitialized NT35510 driver instance.
    #[must_use]
    pub const fn new() -> Self {
        Self { initialized: false }
    }

    /// Return whether the panel has completed initialization.
    #[must_use]
    pub const fn is_initialized(&self) -> bool {
        self.initialized
    }

    /// Probe whether an NT35510 is connected by reading its ID registers.
    ///
    /// Returns `Ok(())` if the panel responds with expected NT35510 IDs.
    /// Returns `Err(Error::ProbeMismatch(id))` if a different panel responds.
    /// Returns `Err(Error::DsiRead)` if DSI reads fail entirely.
    /// # On a host in video mode
    ///
    /// See the note on [`read_id`](Self::read_id): a read in the video stream
    /// needs a host that re-synchronises the link after it, or no video at all.
    pub fn probe(&mut self, dsi_host: &mut impl DsiHostCtrlIo) -> Result<(), Error> {
        match self.read_id(dsi_host, NT35510_CMD_RDID2) {
            Ok(id) if id == NT35510_ID2_EXPECTED => return Ok(()),
            Ok(id) => return Err(Error::ProbeMismatch(id)),
            Err(_) => {}
        }

        match self.read_id(dsi_host, NT35510_CMD_RDID1) {
            Ok(id) if id == NT35510_ID1_EXPECTED => Ok(()),
            Ok(id) => Err(Error::ProbeMismatch(id)),
            Err(_) => Err(Error::DsiRead),
        }
    }

    /// Check if an NT35510 panel is connected by reading ID registers.
    /// Returns `Ok(true)` if NT35510 is detected and `Ok(false)` otherwise.
    /// # On a host in video mode
    ///
    /// See the note on [`read_id`](Self::read_id): a read in the video stream
    /// needs a host that re-synchronises the link after it, or no video at all.
    pub fn id_matches(&mut self, dsi_host: &mut impl DsiHostCtrlIo) -> Result<bool, Error> {
        if let Ok(id) = self.read_id(dsi_host, NT35510_CMD_RDID2) {
            return Ok(id == NT35510_ID2_EXPECTED);
        }

        match self.read_id(dsi_host, NT35510_CMD_RDID1) {
            Ok(id) => Ok(id == NT35510_ID1_EXPECTED),
            Err(_) => Err(Error::DsiRead),
        }
    }

    /// Diagnostic utility: write an incremental ramp pattern to display RAM
    /// and read the same length back, to exercise the DSI bus both ways.
    ///
    /// Writes patterns of decreasing length (17 down to 1 byte) via
    /// [`RAMWR`](NT35510_CMD_RAMWR) and reads each back via
    /// [`RAMRD`](NT35510_CMD_RAMRD). `Ok(())` means every write and every read
    /// *completed*; **it does not compare what was read with what was
    /// written** — a link that returns other bytes still passes. Useful in
    /// bring-up to tell "reads do not work at all" from "they do".
    ///
    /// Matches [`Otm8009A::memory_check`](https://docs.rs/otm8009a/latest/otm8009a/struct.Otm8009A.html#method.memory_check).
    /// # On a host in video mode
    ///
    /// See the note on [`read_id`](Self::read_id): a read in the video stream
    /// needs a host that re-synchronises the link after it, or no video at all.
    pub fn memory_check<D: DsiHostCtrlIo>(&mut self, dsi_host: &mut D) -> Result<(), Error> {
        let ramp = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17];
        let mut buf = [0u8; 17];
        for i in (1..17).rev() {
            dsi_host
                .write(DsiWriteCommand::DcsLongWrite {
                    arg: NT35510_CMD_RAMWR,
                    data: &ramp[..i],
                })
                .map_err(|_| Error::DsiWrite)?;
            dsi_host
                .read(
                    DsiReadCommand::DcsShort {
                        arg: NT35510_CMD_RAMRD,
                    },
                    &mut buf[..i],
                )
                .map_err(|_| Error::DsiRead)?;
        }
        Ok(())
    }

    /// Initialize the panel with an explicit configuration.
    ///
    /// This is the primary init method. Configures orientation, color format,
    /// and color map based on the provided [`Nt35510Config`].
    ///
    /// A second call does nothing and returns `Ok(())` while the panel is
    /// initialized; after [`sleep_in`](Self::sleep_in) or
    /// [`soft_reset`](Self::soft_reset) it runs the whole sequence again.
    /// `config.cols` and `config.rows` set the column and row address window;
    /// the rotation in `config.mode` is the one of the 480x800 panel this
    /// driver was written for.
    pub fn init_with_config<D: DelayNs>(
        &mut self,
        dsi_host: &mut impl DsiHostCtrlIo,
        delay: &mut D,
        config: Nt35510Config,
    ) -> Result<(), Error> {
        if self.initialized {
            return Ok(());
        }

        if config.cols == 0 || config.rows == 0 {
            return Err(Error::InvalidDimensions);
        }

        // NT35510 power-on sequence. Values from ST BSP nt35510.c (Frida 3K138 panel).
        // Each register's function is documented inline from the ST C code comments.

        // Page 1: power rail and voltage initialization.
        self.write_reg(
            dsi_host,
            NT35510_CMD_SETEXTC,
            &[0x55, 0xAA, 0x52, 0x08, 0x01],
        )?; // LV2: Page 1 enable
        self.write_reg(dsi_host, NT35510_CMD_B0, &[0x03, 0x03, 0x03])?; // AVDD: 5.2V
        self.write_reg(dsi_host, NT35510_CMD_B6, &[0x46, 0x46, 0x46])?; // AVDD: Ratio
        self.write_reg(dsi_host, NT35510_CMD_B1, &[0x03, 0x03, 0x03])?; // AVEE: -5.2V
        self.write_reg(dsi_host, NT35510_CMD_B7, &[0x36, 0x36, 0x36])?; // AVEE: Ratio
        self.write_reg(dsi_host, NT35510_CMD_B2, &[0x00, 0x00, 0x02])?; // VCL: -2.5V
        self.write_reg(dsi_host, NT35510_CMD_B8, &[0x26, 0x26, 0x26])?; // VCL: Ratio
        self.write_reg(dsi_host, NT35510_CMD_BF, &[0x01])?; // VGH: 15V (free pump)
        self.write_reg(dsi_host, NT35510_CMD_B3, &[0x09, 0x09, 0x09])?;
        self.write_reg(dsi_host, NT35510_CMD_B9, &[0x36, 0x36, 0x36])?; // VGH: Ratio
        self.write_reg(dsi_host, NT35510_CMD_B5, &[0x08, 0x08, 0x08])?; // VGL_REG: -10V
        self.write_reg(dsi_host, NT35510_CMD_BA, &[0x26, 0x26, 0x26])?; // VGLX: Ratio
        self.write_reg(dsi_host, NT35510_CMD_BC, &[0x00, 0x80, 0x00])?; // VGMP/VGSP: 4.5V/0V
        self.write_reg(dsi_host, NT35510_CMD_BD, &[0x00, 0x80, 0x00])?; // VGMN/VGSN: -4.5V/0V
        self.write_reg(dsi_host, NT35510_CMD_BE, &[0x00, 0x50])?; // VCOM: -1.325V

        // Page 0: display timing and control.
        self.write_reg(
            dsi_host,
            NT35510_CMD_SETEXTC,
            &[0x55, 0xAA, 0x52, 0x08, 0x00],
        )?; // LV2: Page 0 enable
        self.write_reg(dsi_host, NT35510_CMD_B1, &[0xFC, 0x00])?; // Display control
        self.write_reg(dsi_host, NT35510_CMD_B6, &[0x03])?; // Src hold time
        self.write_reg(dsi_host, NT35510_CMD_B5, &[0x51])?;
        self.write_reg(dsi_host, NT35510_CMD_B7, &[0x00, 0x00])?; // Gate EQ control
        self.write_reg(dsi_host, NT35510_CMD_B8, &[0x01, 0x02, 0x02, 0x02])?; // Src EQ control (Mode2)
        self.write_reg(dsi_host, NT35510_CMD_BC, &[0x00, 0x00, 0x00])?; // Inv. mode (2-dot)
        self.write_reg(dsi_host, NT35510_CMD_CC, &[0x03, 0x00, 0x00])?;
        self.write_reg(dsi_host, NT35510_CMD_BA, &[0x01])?;

        // TE on, pixel format, orientation — all before sleep out
        self.write_cmd(
            dsi_host,
            NT35510_CMD_TEEON,
            NT35510_TEEON_VBLANKING_INFO_ONLY,
        )?;
        self.write_cmd(dsi_host, NT35510_CMD_COLMOD, NT35510_COLMOD_RGB888)?;

        // NT35510 datasheet: wait 200ms after COLMOD before MADCTL.
        // ST BSP comment: "Add a delay, otherwise MADCTL not taken."
        delay.delay_us(200_000);

        let mut madctl = match config.mode {
            Mode::Portrait => NT35510_MADCTL_PORTRAIT,
            Mode::Landscape => NT35510_MADCTL_LANDSCAPE,
        };
        if config.color_map == ColorMap::Bgr {
            madctl |= NT35510_MADCTL_BGR;
        }
        self.write_cmd(dsi_host, NT35510_CMD_MADCTL, madctl)?;

        let last_col = (config.cols - 1).to_be_bytes();
        let last_row = (config.rows - 1).to_be_bytes();
        self.write_reg(
            dsi_host,
            NT35510_CMD_CASET,
            &[0x00, 0x00, last_col[0], last_col[1]],
        )?;
        self.write_reg(
            dsi_host,
            NT35510_CMD_RASET,
            &[0x00, 0x00, last_row[0], last_row[1]],
        )?;

        // NT35510 datasheet: tSLPOUT ≥ 120ms after SLPOUT command.
        self.write_cmd0(dsi_host, NT35510_CMD_SLPOUT)?;
        delay.delay_us(120_000);

        // Re-set pixel format after sleep out (panel may reset COLMOD on wake)
        self.write_cmd(dsi_host, NT35510_CMD_COLMOD, NT35510_COLMOD_RGB888)?;
        if config.color_format == ColorFormat::Rgb565 {
            self.write_cmd(dsi_host, NT35510_CMD_COLMOD, NT35510_COLMOD_RGB565)?;
        }

        self.write_cmd(dsi_host, NT35510_CMD_WRDISBV, 0x7F)?;
        self.write_cmd(dsi_host, NT35510_CMD_WRCTRLD, NT35510_WRCTRLD_BL_ON)?;
        self.write_cmd(dsi_host, NT35510_CMD_WRCABC, 0x02)?;
        self.write_cmd(dsi_host, NT35510_CMD_WRCABCMB, 0xFF)?;
        self.write_cmd0(dsi_host, NT35510_CMD_DISPON)?;
        self.write_cmd0(dsi_host, NT35510_CMD_RAMWR)?;

        self.initialized = true;
        Ok(())
    }

    /// Initialize the panel with default config (portrait, RGB, RGB888).
    ///
    /// Convenience wrapper for [`init_with_config`](Self::init_with_config).
    pub fn init<D: DelayNs>(
        &mut self,
        dsi_host: &mut impl DsiHostCtrlIo,
        delay: &mut D,
    ) -> Result<(), Error> {
        self.init_with_config(dsi_host, delay, Nt35510Config::default())
    }

    /// Initialize the panel in RGB565 mode with custom orientation and color map.
    pub fn init_rgb565<D: DelayNs>(
        &mut self,
        dsi_host: &mut impl DsiHostCtrlIo,
        delay: &mut D,
        mode: Mode,
        color_map: ColorMap,
    ) -> Result<(), Error> {
        let config = Nt35510Config {
            mode,
            color_map,
            color_format: ColorFormat::Rgb565,
            ..Nt35510Config::default()
        };
        self.init_with_config(dsi_host, delay, config)
    }

    /// Initialize the panel in RGB888 mode with custom orientation and color map.
    pub fn init_rgb888<D: DelayNs>(
        &mut self,
        dsi_host: &mut impl DsiHostCtrlIo,
        delay: &mut D,
        mode: Mode,
        color_map: ColorMap,
    ) -> Result<(), Error> {
        let config = Nt35510Config {
            mode,
            color_map,
            color_format: ColorFormat::Rgb888,
            ..Nt35510Config::default()
        };
        self.init_with_config(dsi_host, delay, config)
    }

    /// Enable tearing effect (TE) output on the TE pin.
    ///
    /// After calling this, the TE pin pulses at each VBlank boundary.
    /// Pass `on_line = 0` for standard VBlank-only mode.
    ///
    /// Matches [`Otm8009A::enable_te_output`](https://docs.rs/otm8009a/latest/otm8009a/struct.Otm8009A.html#method.enable_te_output).
    pub fn enable_te_output<D: DsiHostCtrlIo>(
        &mut self,
        on_line: u16,
        dsi: &mut D,
    ) -> Result<(), Error> {
        self.write_long(dsi, NT35510_CMD_STESL, &on_line.to_be_bytes())?;
        self.write_cmd(dsi, NT35510_CMD_TEEON, NT35510_TEEON_VBLANKING_INFO_ONLY)?;
        Ok(())
    }

    /// Disable tearing effect output.
    pub fn disable_te_output<D: DsiHostCtrlIo>(&mut self, dsi: &mut D) -> Result<(), Error> {
        self.write_cmd0(dsi, NT35510_CMD_TEOFF)
    }

    /// Set display brightness level.
    ///
    /// `brightness`: 0x00 (off) to 0xFF (maximum). Default at init is 0x7F.
    pub fn set_brightness<D: DsiHostCtrlIo>(
        &mut self,
        dsi: &mut D,
        brightness: u8,
    ) -> Result<(), Error> {
        self.write_cmd(dsi, NT35510_CMD_WRDISBV, brightness)
    }

    /// Enable or disable the backlight via WRCTRLD.
    pub fn set_backlight<D: DsiHostCtrlIo>(&mut self, dsi: &mut D, on: bool) -> Result<(), Error> {
        let val = if on {
            NT35510_WRCTRLD_BL_ON
        } else {
            NT35510_WRCTRLD_BL_OFF
        };
        self.write_cmd(dsi, NT35510_CMD_WRCTRLD, val)
    }

    /// Turn the display off and enter sleep mode.
    ///
    /// The panel drops its configuration when it sleeps: the driver forgets it
    /// too, and the next `init…` runs the whole sequence again.
    pub fn sleep_in<D: DelayNs>(
        &mut self,
        dsi: &mut impl DsiHostCtrlIo,
        delay: &mut D,
    ) -> Result<(), Error> {
        self.write_cmd0(dsi, NT35510_CMD_DISPOFF)?;
        delay.delay_us(120_000);
        self.write_cmd0(dsi, NT35510_CMD_SLPIN)?;
        self.initialized = false;
        Ok(())
    }

    /// Exit sleep mode. This configures nothing.
    ///
    /// Waking does not bring back what [`sleep_in`](Self::sleep_in) or
    /// [`soft_reset`](Self::soft_reset) dropped: the panel is at its defaults,
    /// so `is_initialized()` stays `false` and the next `init…` runs.
    pub fn sleep_out<D: DelayNs>(
        &mut self,
        dsi: &mut impl DsiHostCtrlIo,
        delay: &mut D,
    ) -> Result<(), Error> {
        self.write_cmd0(dsi, NT35510_CMD_SLPOUT)?;
        delay.delay_us(120_000);
        Ok(())
    }

    /// Perform a software reset: the panel returns to its power-on defaults.
    pub fn soft_reset<D: DelayNs>(
        &mut self,
        dsi: &mut impl DsiHostCtrlIo,
        delay: &mut D,
    ) -> Result<(), Error> {
        self.write_cmd0(dsi, NT35510_CMD_SWRESET)?;
        delay.delay_us(5_000);
        self.initialized = false;
        Ok(())
    }

    /// Enable or disable display inversion.
    pub fn set_inversion<D: DsiHostCtrlIo>(
        &mut self,
        dsi: &mut D,
        inverted: bool,
    ) -> Result<(), Error> {
        let cmd = if inverted {
            NT35510_CMD_INVON
        } else {
            NT35510_CMD_INVOFF
        };
        self.write_cmd0(dsi, cmd)
    }

    /// Turn the display on without changing sleep state.
    pub fn set_display_on<D: DsiHostCtrlIo>(&mut self, dsi: &mut D) -> Result<(), Error> {
        self.write_cmd0(dsi, NT35510_CMD_DISPON)
    }

    /// Turn the display off without entering sleep mode.
    pub fn set_display_off<D: DsiHostCtrlIo>(&mut self, dsi: &mut D) -> Result<(), Error> {
        self.write_cmd0(dsi, NT35510_CMD_DISPOFF)
    }

    /// Read the current display brightness.
    /// # On a host in video mode
    ///
    /// See the note on [`read_id`](Self::read_id): a read in the video stream
    /// needs a host that re-synchronises the link after it, or no video at all.
    pub fn read_brightness<D: DsiHostCtrlIo>(&mut self, dsi: &mut D) -> Result<u8, Error> {
        self.read_id(dsi, NT35510_CMD_RDDISBV)
    }

    /// Read a raw NT35510 identification register.
    /// # On a host in video mode
    ///
    /// A read is a bus turn-around in the middle of the video stream. On the
    /// STM32F469I-DISCO it now and then left the panel reading the stream a
    /// byte or two off — every line displaced, the colours rotated — until the
    /// board package stopped and started its DSI host after each read
    /// (embassy-stm32f469i-disco#48, 2026-12-21). ST's board file for that
    /// board reads only before video runs, then hardware-resets the panel. A
    /// host that does neither should not call this while video runs; the
    /// crate cannot know.
    pub fn read_id(&self, dsi_host: &mut impl DsiHostCtrlIo, cmd: u8) -> Result<u8, Error> {
        let mut id = [0u8; 1];
        dsi_host
            .read(DsiReadCommand::DcsShort { arg: cmd }, &mut id)
            .map_err(|_| Error::DsiRead)?;
        Ok(id[0])
    }

    /// Read the current panel scan line.
    /// # On a host in video mode
    ///
    /// See the note on [`read_id`](Self::read_id): a read in the video stream
    /// needs a host that re-synchronises the link after it, or no video at all.
    pub fn get_scan_line<D: DsiHostCtrlIo>(&mut self, dsi: &mut D) -> Result<u16, Error> {
        let mut scan_line = [0u8; 2];
        dsi.read(
            DsiReadCommand::DcsShort {
                arg: NT35510_CMD_GSL,
            },
            &mut scan_line,
        )
        .map_err(|_| Error::DsiRead)?;
        Ok(u16::from_be_bytes(scan_line))
    }

    /// Send a DCS command that takes no parameter — the short write with no
    /// parameter (`DCS short write, 0 parameter`), not a one-parameter write
    /// with a zero attached. `SLPOUT`, `DISPON`, `DISPOFF`, `SLPIN`, `SWRESET`,
    /// `RAMWR`, `INVON`, `INVOFF` and `TEOFF` are such commands.
    fn write_cmd0(&self, dsi_host: &mut impl DsiHostCtrlIo, cmd: u8) -> Result<(), Error> {
        dsi_host
            .write(DsiWriteCommand::DcsShortP0 { arg: cmd })
            .map_err(|_| Error::DsiWrite)
    }

    /// Send a single-byte DCS write command.
    fn write_cmd(
        &self,
        dsi_host: &mut impl DsiHostCtrlIo,
        cmd: u8,
        param: u8,
    ) -> Result<(), Error> {
        dsi_host
            .write(DsiWriteCommand::DcsShortP1 {
                arg: cmd,
                data: param,
            })
            .map_err(|_| Error::DsiWrite)
    }

    /// Send a DCS long write.
    fn write_long(
        &self,
        dsi_host: &mut impl DsiHostCtrlIo,
        cmd: u8,
        data: &[u8],
    ) -> Result<(), Error> {
        dsi_host
            .write(DsiWriteCommand::DcsLongWrite { arg: cmd, data })
            .map_err(|_| Error::DsiWrite)
    }

    /// Send a register write using short or long DCS form as needed.
    fn write_reg(
        &self,
        dsi_host: &mut impl DsiHostCtrlIo,
        reg: u8,
        data: &[u8],
    ) -> Result<(), Error> {
        if data.is_empty() {
            self.write_cmd0(dsi_host, reg)
        } else if data.len() == 1 {
            self.write_cmd(dsi_host, reg, data[0])
        } else {
            self.write_long(dsi_host, reg, data)
        }
    }
}
