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
//! through this crate, and hands out the DSI host: the tour takes the panel's
//! driver in hand and makes each call itself over it.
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
use hil_screens::suite;
use nt35510::{
    ColorFormat, ColorMap, Mode, Nt35510, Nt35510Config, NT35510_CMD_RDID1, NT35510_CMD_RDID2,
    NT35510_CMD_RDID3, PANEL_HEIGHT, PANEL_WIDTH,
};
use nt35510_stm32f469i_disco::screens::{self, Screen};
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

/// A step's screen.
fn screen(board: &mut Board, s: &Screen) {
    let mut fb = board.display.fb();
    screens::draw(&mut fb, s);
}

/// The panel with something on it worth looking at while a call is made.
fn card(board: &mut Board) {
    let mut fb = board.display.fb();
    suite::pattern(&mut fb, suite::Pattern::TextAndBorders);
}

/// Built with `--features camera`, for a rig that photographs every screen:
/// each hold lasts longer, and each says its name over RTT before it starts,
/// so the camera knows which screen it is looking at (`HOLD <name>`).
const CAMERA: bool = cfg!(feature = "camera");
/// Seconds added to every hold for a camera.
const CAMERA_EXTRA_SECS: u64 = 4;

async fn hold_as(board: &mut Board, secs: Option<u64>, name: &str) {
    info!("HOLD {}", name);
    // Zero seconds is "for as long as the person takes": nobody's tap is needed for a camera.
    let longer =
        secs.and_then(|s| (s != 0).then_some(s + if CAMERA { CAMERA_EXTRA_SECS } else { 0 }));
    hold(board, longer).await;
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
    screen(board, &screens::READS);
    {
        let mut fb = board.display.fb();
        screens::line(
            &mut fb,
            160,
            format_args!("0xDA {:02X}    0xDB {:02X}    0xDC {:02X}", da, db, dc),
        );
        screens::value(&mut fb, 190, "id_matches", matches as usize);
    }
    hold_as(board, Some(5), "1 probe").await;

    // ── 2. set_brightness, read_brightness ───────────────────────────
    //
    // A write takes effect at the panel's next frame: read back at once and
    // the answer is what was in effect before. So the tour waits a frame.
    screen(board, &screens::BRIGHTNESS);
    hold_as(board, Some(3), "2 brightness").await;
    for v in [255u8, 128, 64, 16, 255] {
        call(board, panel, |p, h, _| p.set_brightness(h, v))?;
        Timer::after(Duration::from_millis(40)).await;
        let back = call(board, panel, |p, h, _| p.read_brightness(h))?;
        info!("set_brightness({}) -> read_brightness = {}", v, back);
        {
            let mut fb = board.display.fb();
            screens::value(&mut fb, 160, "set to", v as usize);
            screens::value(&mut fb, 190, "read back", back as usize);
        }
        Timer::after(Duration::from_millis(1500)).await;
    }

    // ── 3. set_backlight ─────────────────────────────────────────────
    screen(board, &screens::BACKLIGHT);
    hold_as(board, Some(4), "3 backlight").await;
    call(board, panel, |p, h, _| p.set_backlight(h, false))?;
    info!("set_backlight(false)");
    Timer::after(Duration::from_millis(2500)).await;
    call(board, panel, |p, h, _| p.set_backlight(h, true))?;
    info!("set_backlight(true)");
    hold_as(board, Some(2), "3 back").await;

    // ── 4. set_inversion ─────────────────────────────────────────────
    screen(board, &screens::INVERSION);
    hold_as(board, Some(4), "4 inversion").await;
    {
        let mut fb = board.display.fb();
        suite::pattern(&mut fb, suite::Pattern::ColourBars);
    }
    hold_as(board, Some(3), "4 bars").await;
    call(board, panel, |p, h, _| p.set_inversion(h, true))?;
    info!("set_inversion(true)");
    hold_as(board, Some(3), "4 inverted").await;
    call(board, panel, |p, h, _| p.set_inversion(h, false))?;
    info!("set_inversion(false)");
    hold_as(board, Some(2), "4 restored").await;

    // ── 5. set_display_off, set_display_on ───────────────────────────
    screen(board, &screens::DISPLAY);
    hold_as(board, Some(4), "5 display off/on").await;
    call(board, panel, |p, h, _| p.set_display_off(h))?;
    info!("set_display_off");
    Timer::after(Duration::from_millis(2500)).await;
    call(board, panel, |p, h, _| p.set_display_on(h))?;
    info!("set_display_on");
    hold_as(board, Some(2), "5 back").await;

    // ── 6. sleep_in, sleep_out ───────────────────────────────────────
    //
    // What the tour is for: waking is not the inverse of sleeping. `sleep_in`
    // turns the display off first and marks the driver uninitialised;
    // `sleep_out` sends SLPOUT and waits, and nothing else — the display
    // stays off until `set_display_on`.
    screen(board, &screens::SLEEP);
    hold_as(board, Some(6), "6 sleep and wake").await;
    call(board, panel, |p, h, d| p.sleep_in(h, d))?;
    info!("sleep_in: is_initialized = {}", panel.is_initialized());
    Timer::after(Duration::from_millis(2500)).await;
    call(board, panel, |p, h, d| p.sleep_out(h, d))?;
    info!("sleep_out: awake, the display still off");
    Timer::after(Duration::from_millis(2000)).await;
    call(board, panel, |p, h, _| p.set_display_on(h))?;
    info!("set_display_on: the image is back");
    hold_as(board, Some(3), "6 image back").await;

    // ── 7. soft_reset, init_with_config ──────────────────────────────
    screen(board, &screens::RESET);
    hold_as(board, Some(7), "7 reset and init").await;
    card(board);
    hold_as(board, Some(2), "7 card").await;
    call(board, panel, |p, h, d| p.soft_reset(h, d))?;
    info!("soft_reset: is_initialized = {}", panel.is_initialized());
    hold_as(board, Some(3), "7 after reset").await;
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
    hold_as(board, Some(3), "7 re-initialised").await;

    // ── 8. enable_te_output, get_scan_line, disable_te_output ───────
    screen(board, &screens::SCAN_LINE);
    call(board, panel, |p, h, _| p.enable_te_output(PANEL_HEIGHT, h))?;
    info!("enable_te_output({})", PANEL_HEIGHT);
    let end = Instant::now() + Duration::from_secs(6);
    while Instant::now() < end {
        if let Ok(n) = call(board, panel, |p, h, _| p.get_scan_line(h)) {
            let mut fb = board.display.fb();
            screens::value(&mut fb, 160, "scan line", n as usize);
        }
        Timer::after(Duration::from_millis(100)).await;
    }
    call(board, panel, |p, h, _| p.disable_te_output(h))?;
    info!("disable_te_output");
    hold_as(board, Some(2), "8 te/scan line").await;

    // ── 9. memory_check ──────────────────────────────────────────────
    screen(board, &screens::MEMORY);
    hold_as(board, Some(4), "9 memory check").await;
    call(board, panel, |p, h, _| p.memory_check(h))?;
    info!("memory_check: ok");
    card(board);
    hold_as(board, Some(3), "9 card").await;

    screen(board, &screens::OVER);
    hold_as(board, Some(6), "the tour is over").await;
    Ok(())
}

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let p = embassy_stm32::init(config_180());
    let mut board = Board::try_new(p, BoardHint::ForceNt35510).expect("the board");
    // One driver for the whole tour: it remembers whether it is initialised.
    let mut panel = Nt35510::new();

    screen(&mut board, &screens::INTRO);
    hold_as(&mut board, Some(0), "intro").await;

    loop {
        if let Err(e) = tour(&mut board, &mut panel).await {
            error!("the tour stopped: {:?}", e);
            screen(&mut board, &screens::STOPPED);
            loop {
                Timer::after(Duration::from_secs(3600)).await;
            }
        }
    }
}
