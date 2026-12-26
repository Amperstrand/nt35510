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
| one register, once | 1 of 1 | not moved (24 photographs on 2026-12-25; 1 on the 26th) |
| one register, ten times, a second apart | 10 of 10 | not moved (36; 9) |
| fifteen registers, eight rounds, back to back | 120 of 120 | **torn on 2026-12-25** for as long as the rounds ran (42 photographs); **not moved on 2026-12-26** (11 photographs) |

The two back-to-back runs differ in build and in camera, and neither is withdrawn: the
first ran a build made before its examples were committed and before the package's landscape
porches changed, through `conwrt-bench`'s camera; the second a build hashed before it ran,
through the package's page, ten photographs 0.4 s apart. What made the tear and what took it
away is not known from photographs (the package's #15).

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

    python3 benchrun.py follow --tag read-with-picture --elf elhs/read_with_picture --zoom 1.0 --ev -1.5 --settle-camera 6 --settle 8 --many read_during=10 --until read_after --max 240
    python3 opticalhil.py check --run RUN/read-with-picture --rig RIG.json --all

in the package's `tools/panel-cam`, on the bench its `docs/labgrid.md` names.
