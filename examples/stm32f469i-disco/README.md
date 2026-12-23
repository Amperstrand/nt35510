# The nt35510 crate on the STM32F469I-DISCO

A tour of the [`nt35510`](https://github.com/Amperstrand/nt35510) crate on
the board it was written for. Each step is **one call of the crate**: the
screen names the call and says what the panel should do, the panel does it,
and what the panel answered is written over RTT as well.

It is a sample, meant to be copied: it takes the panel's driver in hand and
makes each call itself, over the DSI host the board support package hands
out.

## Run it

```sh
cd examples/stm32f469i-disco
cargo run --release
```

An ST-LINK (the board's own, or a probe) and `probe-rs` are all it needs.
Built with `--features camera`, every screen is held longer and announces
itself over RTT (`HOLD <name>`), for a rig that photographs each one.
Tap the panel, or press the blue USER button, to go on at once; a step also
goes on by itself after a few seconds. The whole tour is about two minutes.

## What it shows

| Step | The call | What the panel does |
|---|---|---|
| 1 | `probe`, `id_matches`, `read_id` | — its answers are on the screen and in the log |
| 2 | `set_brightness`, `read_brightness` | the backlight dims in five steps |
| 3 | `set_backlight` | dark, then what was there comes back |
| 4 | `set_inversion` | eight bars, inverted |
| 5 | `set_display_off`, `set_display_on` | the image leaves and returns unchanged |
| 6 | `sleep_in`, `sleep_out` | asleep; awake — **and still dark**, until `set_display_on` |
| 7 | `soft_reset`, `init_with_config` | the panel as at power-up, then initialised again |
| 8 | `enable_te_output`, `get_scan_line`, `disable_te_output` | the line being scanned out, counted live |
| 9 | `memory_check` | a ramp written and read back |

Two things the tour taught on its first day on the board (2026-12-21), with a
camera on the panel:

- **A read is a bus turn-around in the video stream.** Now and then the panel
came out of it reading the stream a byte or two off — every line displaced,
the colours rotated — and stayed so. The board package now stops and starts
  its DSI host after every read ([embassy-stm32f469i-disco#48]), which undoes
  it; its own board file from ST never reads while video runs at all.
- **A write takes effect at the next frame.** `read_brightness` straight after
  `set_brightness` answers with the value that was in effect, so the tour waits
  a frame before reading back.

Step 6 is the one to read twice: waking is not the inverse of sleeping.
`sleep_in` turns the display off before it sleeps; `sleep_out` sends `SLPOUT`
and waits, and nothing else.

## How it depends

- `nt35510` by path: in this repository the sample exercises the tree it sits
  in. From a release it is `nt35510 = "0.2.2"`.
- `embassy-stm32f469i-disco` and its `hil-screens`, by git revision: the
  package brings the panel up (DSI, LTDC, SDRAM, touch) and draws the
  sample's screens. They are pinned to one revision so the sample builds the
  same everywhere; bump both together. For now that revision is on an
  integration branch, `integration/screens-and-read-fix`, which carries the
  screens (#46) and the read fix (#48) before either is on `main`.
- The board's dependencies are behind a feature, `board` (the default), so
  the sample's words can be checked on the host without the chip:

  ```sh
  cargo test --target x86_64-unknown-linux-gnu --no-default-features --test fit
  ```

  draws every screen the tour shows into a panel the size of the real one,
  which fails on a pixel outside it. The intro's first title did not fit, and
  only the camera saw it.

## Licence

`MIT OR Apache-2.0`, like the crate.
