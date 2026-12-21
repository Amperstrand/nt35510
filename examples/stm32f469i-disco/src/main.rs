//! The nt35510 crate on the STM32F469I-DISCO: a tour of what it does.
//!
//! Each step is one call of the crate. The screen names the call and says
//! what the panel should do; the panel does it; and what the panel answered
//! is also written over RTT (`cargo run --release` prints it).
//!
//! Tap the panel, or press the blue USER button, to go on at once; a step
//! also goes on by itself after a few seconds.
//!
//! The board support package brings the panel up when the board is created,
//! through this crate. The tour then takes the panel's driver in hand and
//! makes each call itself, over the DSI host the package hands out.
//!
//! From this directory:
//!
//! ```text
//! cargo run --release
//! ```

#![no_std]
#![no_main]

use defmt::{error, info};
use embassy_executor::Spawner;
use embassy_stm32f469i_disco::{config_180, Board, BoardHint, DsiHostAdapter};
use embassy_time::{Delay, Duration, Instant, Timer};
use embedded_graphics::prelude::*;
use hil_screens::{colors, line, suite, value, MARGIN};
use nt35510::{
    ColorFormat, ColorMap, Mode, Nt35510, Nt35510Config, NT35510_CMD_RDID1, NT35510_CMD_RDID2,
    NT35510_CMD_RDID3, PANEL_HEIGHT, PANEL_WIDTH,
};
use {defmt_rtt as _, panic_probe as _};

type Result<T> = core::result::Result<T, nt35510::Error>;

/// Makes one call of the crate on the panel. The DSI host is borrowed from the
/// board for the call and given back with it.
fn call<R>(
    board: &mut Board,
    panel: &mut Nt35510,
    f: impl for<'a, 'd> FnOnce(&mut Nt35510, &mut DsiHostAdapter<'a, 'd>, &mut Delay) -> Result<R>,
) -> Result<R> {
    let mut delay = Delay;
    let mut host = DsiHostAdapter::new(board.display.dsi());
    f(panel, &mut host, &mut delay)
}

/// A step's screen: the call it shows, and what the panel should do.
fn screen(board: &mut Board, title: &str, lines: &[&str]) {
    let mut fb = board.display.fb();
    hil_screens::prompt(&mut fb, title, lines, "Tap, or press USER, to go on");
}

/// The panel with something on it worth looking at while a call is made.
fn card(board: &mut Board) {
    let mut fb = board.display.fb();
    suite::pattern(&mut fb, suite::Pattern::TextAndBorders);
}

/// A reading on the screen, in the space under the instructions.
fn reading(board: &mut Board, at: i32, label: &str, n: usize) {
    let mut fb = board.display.fb();
    value(&mut fb, Point::new(MARGIN, at), label, n);
}

/// Waits for a tap or the button — or for `secs`, if given — and then for the
/// finger to lift, so the same touch does not skip the next step too.
async fn hold(board: &mut Board, secs: Option<u64>) {
    let touched = |board: &mut Board| {
        board.user_button.0.is_high() || matches!(board.touch.get_touch(), Ok(Some(_)))
    };
    let deadline = secs.map(|s| Instant::now() + Duration::from_secs(s));
    while !touched(board) && deadline.is_none_or(|d| Instant::now() < d) {
        Timer::after(Duration::from_millis(20)).await;
    }
    while touched(board) {
        Timer::after(Duration::from_millis(20)).await;
    }
}

/// The tour. Each block is one call, in the order the crate's documentation
/// lists them.
async fn tour(board: &mut Board, panel: &mut Nt35510) -> Result<()> {
    // ── 1. Reads: the panel answers over DSI ──────────────────────────
    //
    // `read_id` reads any register that answers with one byte. `id_matches`
    // and `probe` read the ID registers and compare.
    let (da, db, dc) = call(board, panel, |p, h, _| {
        Ok((
            p.read_id(h, NT35510_CMD_RDID1)?,
            p.read_id(h, NT35510_CMD_RDID2)?,
            p.read_id(h, NT35510_CMD_RDID3)?,
        ))
    })?;
    let matches = call(board, panel, |p, h, _| p.id_matches(h))?;
    let probed = call(board, panel, |p, h, _| p.probe(h));
    info!("read_id: 0xDA={:02X} 0xDB={:02X} 0xDC={:02X}", da, db, dc);
    info!("id_matches: {}; probe: {:?}", matches, probed);

    screen(
        board,
        "1. probe, id_matches, read_id",
        &[
            "Three reads over DSI. What the",
            "panel answered is below; the same",
            "is in the log over RTT.",
        ],
    );
    {
        let mut fb = board.display.fb();
        line(
            &mut fb,
            format_args!("0xDA {:02X}    0xDB {:02X}    0xDC {:02X}", da, db, dc),
            Point::new(MARGIN, 160),
            colors::TEXT,
        );
    }
    reading(board, 190, "id_matches", matches as usize);
    hold(board, Some(5)).await;

    // ── 2. set_brightness, read_brightness ───────────────────────────
    screen(
        board,
        "2. set_brightness, read_brightness",
        &[
            "The backlight dims in five steps,",
            "and each value is read back.",
        ],
    );
    hold(board, Some(3)).await;
    for v in [255u8, 128, 64, 16, 255] {
        call(board, panel, |p, h, _| p.set_brightness(h, v))?;
        let back = call(board, panel, |p, h, _| p.read_brightness(h))?;
        info!("set_brightness({}) -> read_brightness = {}", v, back);
        reading(board, 160, "set to", v as usize);
        reading(board, 190, "read back", back as usize);
        Timer::after(Duration::from_millis(1500)).await;
    }

    // ── 3. set_backlight ─────────────────────────────────────────────
    screen(
        board,
        "3. set_backlight",
        &[
            "The backlight goes off, and what",
            "is on the panel goes dark with it.",
            "It comes back as it was: the image",
            "stayed in the panel's memory.",
        ],
    );
    hold(board, Some(4)).await;
    call(board, panel, |p, h, _| p.set_backlight(h, false))?;
    info!("set_backlight(false)");
    Timer::after(Duration::from_millis(2500)).await;
    call(board, panel, |p, h, _| p.set_backlight(h, true))?;
    info!("set_backlight(true)");
    hold(board, Some(2)).await;

    // ── 4. set_inversion ─────────────────────────────────────────────
    screen(
        board,
        "4. set_inversion",
        &[
            "Eight bars. Then the same bars with",
            "every colour inverted: white for",
            "black, cyan for red, and so on.",
        ],
    );
    hold(board, Some(4)).await;
    {
        let mut fb = board.display.fb();
        suite::pattern(&mut fb, suite::Pattern::ColourBars);
    }
    hold(board, Some(3)).await;
    call(board, panel, |p, h, _| p.set_inversion(h, true))?;
    info!("set_inversion(true)");
    hold(board, Some(3)).await;
    call(board, panel, |p, h, _| p.set_inversion(h, false))?;
    info!("set_inversion(false)");
    hold(board, Some(2)).await;

    // ── 5. set_display_off, set_display_on ───────────────────────────
    screen(
        board,
        "5. set_display_off, set_display_on",
        &[
            "The image leaves the panel and then",
            "returns, unchanged: turning the",
            "display off stops the scan, and does",
            "not touch the memory.",
        ],
    );
    hold(board, Some(4)).await;
    call(board, panel, |p, h, _| p.set_display_off(h))?;
    info!("set_display_off");
    Timer::after(Duration::from_millis(2500)).await;
    call(board, panel, |p, h, _| p.set_display_on(h))?;
    info!("set_display_on");
    hold(board, Some(2)).await;

    // ── 6. sleep_in, sleep_out ───────────────────────────────────────
    //
    // What the tour is for: waking is not the inverse of sleeping. `sleep_in`
    // turns the display off first and marks the driver uninitialised;
    // `sleep_out` sends SLPOUT and waits, and nothing else — the display
    // stays off until `set_display_on`.
    screen(
        board,
        "6. sleep_in, sleep_out",
        &[
            "Sleep turns the display off, then",
            "puts the panel to sleep. Waking sends",
            "SLPOUT and nothing else: the panel",
            "is awake, and dark. The display is",
            "turned on again by its own call.",
        ],
    );
    hold(board, Some(6)).await;
    call(board, panel, |p, h, d| p.sleep_in(h, d))?;
    info!("sleep_in: is_initialized = {}", panel.is_initialized());
    Timer::after(Duration::from_millis(2500)).await;
    call(board, panel, |p, h, d| p.sleep_out(h, d))?;
    info!("sleep_out: awake, the display still off");
    Timer::after(Duration::from_millis(2000)).await;
    call(board, panel, |p, h, _| p.set_display_on(h))?;
    info!("set_display_on: the image is back");
    hold(board, Some(3)).await;

    // ── 7. soft_reset, init_with_config ──────────────────────────────
    screen(
        board,
        "7. soft_reset, init_with_config",
        &[
            "A reset leaves the panel as it was at",
            "power-up: nothing set, nothing shown.",
            "Then init_with_config sends the whole",
            "sequence again. init, init_rgb888 and",
            "init_rgb565 are this call with the",
            "config filled in for you.",
        ],
    );
    hold(board, Some(7)).await;
    card(board);
    hold(board, Some(2)).await;
    call(board, panel, |p, h, d| p.soft_reset(h, d))?;
    info!("soft_reset: is_initialized = {}", panel.is_initialized());
    hold(board, Some(3)).await;
    let config = Nt35510Config {
        mode: Mode::Portrait,
        color_map: ColorMap::Rgb,
        color_format: ColorFormat::Rgb888,
        cols: PANEL_WIDTH,
        rows: PANEL_HEIGHT,
    };
    call(board, panel, |p, h, d| p.init_with_config(h, d, config))?;
    info!(
        "init_with_config: {:?} {:?} {:?}; is_initialized = {}",
        config.mode,
        config.color_map,
        config.color_format,
        panel.is_initialized()
    );
    card(board);
    hold(board, Some(3)).await;

    // ── 8. enable_te_output, get_scan_line, disable_te_output ───────
    screen(
        board,
        "8. enable_te_output, get_scan_line",
        &[
            "The TE pin is told to pulse at a line",
            "of the frame. The same counter is read",
            "back over DSI: the number below is the",
            "line being scanned out right now.",
        ],
    );
    call(board, panel, |p, h, _| p.enable_te_output(PANEL_HEIGHT, h))?;
    info!("enable_te_output({})", PANEL_HEIGHT);
    let end = Instant::now() + Duration::from_secs(6);
    while Instant::now() < end {
        if let Ok(n) = call(board, panel, |p, h, _| p.get_scan_line(h)) {
            reading(board, 160, "scan line", n as usize);
        }
        Timer::after(Duration::from_millis(100)).await;
    }
    call(board, panel, |p, h, _| p.disable_te_output(h))?;
    info!("disable_te_output");
    hold(board, Some(2)).await;

    // ── 9. memory_check ──────────────────────────────────────────────
    screen(
        board,
        "9. memory_check",
        &[
            "A ramp is written into the panel's",
            "memory and read back, 1 to 17 bytes.",
            "One call, and both paths are checked:",
            "the write and the read.",
        ],
    );
    hold(board, Some(4)).await;
    call(board, panel, |p, h, _| p.memory_check(h))?;
    info!("memory_check: ok");
    card(board);
    hold(board, Some(3)).await;

    screen(
        board,
        "The tour is over",
        &[
            "Every call came back without an error.",
            "What the panel answered is in the log",
            "over RTT. The tour begins again.",
        ],
    );
    hold(board, Some(6)).await;
    Ok(())
}

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let p = embassy_stm32::init(config_180());
    let mut board = Board::try_new(p, BoardHint::ForceNt35510).expect("the board");
    // One driver for the whole tour: it remembers whether it is initialised.
    let mut panel = Nt35510::new();

    screen(
        &mut board,
        "The nt35510 crate, on this board",
        &[
            "Each step is one call of the crate.",
            "The screen says which; the panel does",
            "it. Tap, or press the blue USER button,",
            "to go on; a step also goes on alone.",
        ],
    );
    hold(&mut board, None).await;

    loop {
        if let Err(e) = tour(&mut board, &mut panel).await {
            error!("the tour stopped: {:?}", e);
            screen(
                &mut board,
                "The tour stopped",
                &[
                    "A call came back with an error. It",
                    "is in the log over RTT. Press the",
                    "black reset button to begin again.",
                ],
            );
            loop {
                Timer::after(Duration::from_secs(3600)).await;
            }
        }
    }
}
