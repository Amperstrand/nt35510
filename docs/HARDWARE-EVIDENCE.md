# What the board showed

A board's facts live once, in the board package. This page is the crate's index of them:
what was seen on the NT35510's one verified board, the STM32F469I-DISCO, when, and where the
record is. The records themselves — the photographs' tables, the RTT logs, the register
answers — are the package's:

- `embassy-stm32f469i-disco`: `docs/evidence/calibration-2026-12-26.md`,
  `docs/evidence/nt35510-qualification-2026-12-26.md` (pull request #85),
  `docs/evidence/defect-cards-2026-12-26.md`, and `docs/known-issues.md`.
- The camera bench that takes them: the package's `docs/panel-cam.md`.

## Reads, with a picture up (2026-12-25 and 26)

A read is a bus turn-around in the video stream; a host that does not stop and start its
DSI host after each read moves the picture (2026-12-21; the package's #48). Through the
package the panel is detected by a read (`v0.3.1`, 2026-12-23).

| reads, with the picture up | answered | the picture, photograph against the one before |
|---|---|---|
| one register, once | 1 of 1 | not moved (24 photographs on 2026-12-25; 1 on the 26th; no frame of a recording of the 26th) |
| one register, ten times, a second apart | 10 of 10 | not moved (36; 9; no frame of the same recording, 351 judged) |
| fifteen registers, eight rounds, back to back | 120 of 120 | **torn on 2026-12-25** for as long as the rounds ran (42 photographs); **torn on 2026-12-26 as well** — eight tears, one to a round, 0.29 to 0.34 s each, the time of the round's fifteen reads, and the picture whole in every pause between rounds and after them |

The back-to-back runs are one finding, seen twice. The first ran a build made before its
examples were committed and before the package's landscape porches changed, through
`conwrt-bench`'s camera. The second ran a build hashed before it ran, through the package's
page: its afternoon's eleven photographs were first read as the tear's absence, and were
taken 8 s into a hold whose rounds were over at 6.3 s. The evening's recording of the same
ELF (27 frames a second, every line of the firmware's log on the host's clock) and 48
photographs from the hold's first moment show the tear on that build: **the porches did not
take it away.** The picture is gone for exactly as long as the host is in its read loop — a
stop of 20 ms and a start after every read — and whole the moment the loop ends. The *why*
stays with the driver (the package's #15).

That second recording took the two smaller examples as well, every read's line on the
host's clock: **no frame torn, of 121 across the single read and of 351 across the ten.**
The tear is a burst's, not a read's — a stop of the stream for 20 ms and a start, once,
leave nothing a camera at 27 frames a second sees; fifteen of them every 22 ms leave the
picture gone for as long as they come. A third recording, of the package's `read_cadence`
— the fifteen registers once at each of seven cadences — puts the tear's beginning for this
camera **between 42 and 62 ms a read**: torn through at 22, 30 and 42 ms, no burst torn
through from 62 ms on, single frames touched now and then.

The registers as the panel answers them, the same in all eight rounds and after the
package's own initialisation:

| register | answer | register | answer |
|---|---|---|---|
| `0x0A` | `9c 00 00 00` | `0x2B` | `00 00 03 1f` |
| `0x0B` | `00` | `0x36` | `00` |
| `0x0C` | `07` | `0x3A` | `77` |
| `0x0D` | `00` | `0x52` | `23` after init, `7f` with the picture up |
| `0x0E` | `80` | `0x54` | `2c` |
| `0x0F` | `f0` | `0xDA` | `00` |
| `0x2A` | `00 00 01 df` | `0xDB` | `80` |
| | | `0xDC` | `00` |

`0x2A` and `0x2B` are the address window: 480 columns (0 to 479) and 800 rows (0 to 799).

## Landscape (2026-12-26)

Landscape drew nothing until the package timed the stream with the portrait's porches in
both orientations and gave the panel its long axis as columns — the window `0..799` by
`0..479` — where the header's "landscape" timing, the portrait's porches exchanged, lights
nothing (the package's `aea97e4`, on eight interventions one register at a time on
2026-12-25). Photographed on 2026-12-26: the package's `landscape_cards`, two cards whole in
two photographs, one of them fit to judge by the camera bench's rules; the panel reads its
window back as set. That is the first photograph of a landscape picture on this panel. It
is the package's build that was photographed; this crate's own documentation of what a host
must time is in [`Mode::Landscape`](https://docs.rs/nt35510/latest/nt35510/enum.Mode.html).

## Sleep and wake (2026-12-26)

Asleep, the panel shows nothing but the room's light in it; awake and unconfigured, the
same; configured again, the picture is the one from before sleep — the same photograph,
block for block, as the package's `sleep_wake` example holds it.

## To see it again

    curl -s -X POST 'http://127.0.0.1:8765/control?record=on'
    python3 benchrun.py follow --tag read-with-picture --elf elhs/read_with_picture --zoom 1.0 --ev -1.5 --settle-camera 6 --many read_during=12 --until read_after --max 240
    curl -s -X POST 'http://127.0.0.1:8765/control?record=off'
    python3 opticalhil.py check --run RUN/read-with-picture --rig RIG.json --all

in the package's `tools/panel-cam`, on the bench its `docs/labgrid.md` names.
