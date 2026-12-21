//! The words of the board sample's screens, apart from the program that shows them:
//! so a test on the host can draw each one and fail if it does not fit the panel.
//! The sample's intro overflowed the panel's width on its first day (2026-12-21)
//! and nothing saw it but a camera.

use embedded_graphics::draw_target::DrawTarget;
use hil_screens::{self as screens, colors::TEXT};
use nt35510::PANEL_HEIGHT;

/// A prompt of the tour: a title, lines under it, and what to do next.
pub struct Screen {
    /// The call, or the step.
    pub title: &'static str,
    /// What the panel should do.
    pub lines: &'static [&'static str],
    /// The strip at the foot.
    pub footer: &'static str,
}

/// The strip on every screen but the last.
pub const TAP: &str = "Tap, or press USER, to go on";

/// Before the tour.
pub const INTRO: Screen = Screen {
    title: "nt35510, on this board",
    lines: &[
        "Each step is one call of the crate.",
        "The screen names the call; the panel",
        "does it. Tap, or press USER, to go",
        "on. A step also goes on by itself.",
    ],
    footer: TAP,
};

/// 1: `probe`, `id_matches`, `read_id`.
pub const READS: Screen = Screen {
    title: "1. probe and read_id",
    lines: &[
        "Three reads over DSI. What the",
        "panel answered is below; the same",
        "is in the log over RTT.",
    ],
    footer: TAP,
};

/// 2: `set_brightness`, `read_brightness`.
pub const BRIGHTNESS: Screen = Screen {
    title: "2. set_brightness",
    lines: &[
        "The backlight dims in five steps,",
        "and each value is read back.",
    ],
    footer: TAP,
};

/// 3: `set_backlight`.
pub const BACKLIGHT: Screen = Screen {
    title: "3. set_backlight",
    lines: &[
        "The backlight goes off, and what",
        "is on the panel goes dark with it.",
        "It comes back as it was: the image",
        "stayed in the panel's memory.",
    ],
    footer: TAP,
};

/// 4: `set_inversion`.
pub const INVERSION: Screen = Screen {
    title: "4. set_inversion",
    lines: &[
        "Eight bars. Then the same bars with",
        "every colour inverted: white for",
        "black, cyan for red, and so on.",
    ],
    footer: TAP,
};

/// 5: `set_display_off`, `set_display_on`.
pub const DISPLAY: Screen = Screen {
    title: "5. display off and on",
    lines: &[
        "The image leaves the panel and then",
        "returns, unchanged: turning the",
        "display off stops the scan, and does",
        "not touch the memory.",
    ],
    footer: TAP,
};

/// 6: `sleep_in`, `sleep_out`.
pub const SLEEP: Screen = Screen {
    title: "6. sleep and wake",
    lines: &[
        "Sleep turns the display off, then",
        "puts the panel to sleep. Waking sends",
        "SLPOUT and nothing else: the panel",
        "is awake, and dark. The display is",
        "turned on again by its own call.",
    ],
    footer: TAP,
};

/// 7: `soft_reset`, `init_with_config`.
pub const RESET: Screen = Screen {
    title: "7. soft_reset, then init",
    lines: &[
        "A reset leaves the panel as it was at",
        "power-up: nothing set, nothing shown.",
        "Then init_with_config sends the whole",
        "sequence again. init, init_rgb888 and",
        "init_rgb565 are this call with the",
        "config filled in for you.",
    ],
    footer: TAP,
};

/// 8: `enable_te_output`, `get_scan_line`, `disable_te_output`.
pub const SCAN_LINE: Screen = Screen {
    title: "8. TE and the scan line",
    lines: &[
        "The TE pin is told to pulse at a line",
        "of the frame. The same counter is read",
        "back over DSI: the number below is the",
        "line being scanned out right now.",
    ],
    footer: TAP,
};

/// 9: `memory_check`.
pub const MEMORY: Screen = Screen {
    title: "9. memory_check",
    lines: &[
        "A ramp is written into the panel's",
        "memory and read back, 1 to 17 bytes.",
        "One call, and both paths are checked:",
        "the write and the read.",
    ],
    footer: TAP,
};

/// After the tour.
pub const OVER: Screen = Screen {
    title: "The tour is over",
    lines: &[
        "Every call came back without an error.",
        "What the panel answered is in the log",
        "over RTT. The tour begins again.",
    ],
    footer: TAP,
};

/// When a call comes back with an error.
pub const STOPPED: Screen = Screen {
    title: "The tour stopped",
    lines: &[
        "A call came back with an error. It",
        "is in the log over RTT. Press the",
        "black reset button to begin again.",
    ],
    footer: "Press reset to begin again",
};

/// Every screen, in the order the tour shows them, and the one for an error.
pub const ALL: [&Screen; 12] = [
    &INTRO,
    &READS,
    &BRIGHTNESS,
    &BACKLIGHT,
    &INVERSION,
    &DISPLAY,
    &SLEEP,
    &RESET,
    &SCAN_LINE,
    &MEMORY,
    &OVER,
    &STOPPED,
];

/// Draws a screen: once, and nothing after it.
pub fn draw<D: DrawTarget<Color = embedded_graphics::pixelcolor::Rgb888>>(fb: &mut D, s: &Screen) {
    screens::prompt(fb, s.title, s.lines, s.footer);
}

/// A reading under the instructions: a label and a number.
pub fn value<D: DrawTarget<Color = embedded_graphics::pixelcolor::Rgb888>>(
    fb: &mut D,
    at: i32,
    label: &str,
    n: usize,
) {
    screens::value(
        fb,
        embedded_graphics::prelude::Point::new(screens::MARGIN, at),
        label,
        n,
    );
}

/// One line of text under the instructions, in `color`.
pub fn line<D: DrawTarget<Color = embedded_graphics::pixelcolor::Rgb888>>(
    fb: &mut D,
    at: i32,
    text: core::fmt::Arguments<'_>,
) {
    screens::line(
        fb,
        text,
        embedded_graphics::prelude::Point::new(screens::MARGIN, at),
        TEXT,
    );
}

/// The panel's height, for the last line of a long screen: where a line would
/// run into the strip.
pub const STRIP_TOP: i32 = PANEL_HEIGHT as i32 - 72;
