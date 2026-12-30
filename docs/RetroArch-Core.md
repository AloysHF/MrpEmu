# RetroArch Core

This guide covers installing and running the MrpEmu libretro core for
RetroArch, loading content, and the current feature set.

## Supported Platforms

| Platform | Architecture | Libretro |
|----------|-------------|----------|
| Windows | x86_64 | ✅ (experimental) |
| macOS | x86_64, aarch64 | ✅ (experimental) |
| Linux | x86_64, aarch64 | ✅ (experimental) |
| Switch 1 | aarch64 (libnx) | ✅ (experimental, [Switch Libretro Core](Switch-Libretro-Core.md)) |
| Switch 2 | aarch64 (libounce) | ✅ (experimental, [Switch Libretro Core](Switch-Libretro-Core.md)) |
| PS Vita | armv7 | ✅ (experimental, [PS Vita Libretro Core](PSV-Libretro-Core.md)) |

## Installation

### Manual Installation

Build the libretro core:

```bash
cargo build -p mrpemu-libretro --release
```

Cargo names the cdylib after its lib target, so this produces `mrpemu.dll` on
Windows (`libmrpemu.so` on Linux, `libmrpemu.dylib` on macOS) under
`target/release/`.

RetroArch expects the core file to be named `mrpemu_libretro.<ext>`, so rename
it accordingly before placing it into RetroArch's `cores/` directory. If the
repository ships `mrpemu_libretro.info`, copy it into RetroArch's `info/`
directory so the frontend can display the core metadata.

## Loading Content

1. Open RetroArch and select **Load Core > MrpEmu**.
2. Select **Load Content**.
3. Choose a `.mrp` file.

The core looks for optional device files in RetroArch's **System/BIOS**
directory and then beside the content. Use the same filenames and directory
layout as the [standalone emulator](Standalone-Emulator.md#optional-device-files).

If a download returns to the title, place the required plugin (for
example `plugins/netpay.mrp`) under System/BIOS and reload the content.
Old cached copies of the running game under a plugin name are ignored.
SMS and registration responses are simulated locally.

## Current Features

- `.mrp` content loading
- RGB565 video at 240×320 by default; known package builds boot at their
  original size through the shipped resolution database, and the
  Resolution core option forces a size (applies after a reset). File and
  folder names are never used to guess a resolution.
- Content reset with the original screen geometry
- RetroPad and keyboard (`RETRO_DEVICE_KEYBOARD`) input mapped to the phone
  keypad
- An on-screen phone keypad drawn around the guest screen — a dock in
  portrait, side rails in landscape (Virtual Phone Keypad core option)

## Controls

For touchscreen applications, tap and drag on the game image with one finger
or the left mouse button. The core reads the frontend's pointer alongside
RetroPad input.

| Phone input | RetroPad |
| --- | --- |
| Direction keys | D-pad, left/right sticks |
| OK | Start |
| Left soft key | A |
| Right soft key | B |
| `*` | X |
| `#` | Y |
| Digits 0–9 | Hold L3 + D-pad/sticks (1–4 up, down, left, right), A/B/X/Y (5–8), Start (9), L (0) |

L3 is a pure modifier: while held, the normal pad keys are suppressed and the
chords type the numeric keypad; L3 alone sends no key. L is only used for `0`
inside the number layer. R, Select, L2, R2, and R3 are unused and have no
alias mappings. The input descriptors registered with the frontend expose the
same layout.

### Keyboard

Keyboard input is polled through `RETRO_DEVICE_KEYBOARD` and mirrors the
standalone default layout:

| Host key | Guest key |
| --- | --- |
| `0`–`9` | Digits 0–9 |
| Arrow keys | Direction keys |
| `X` | Left soft key |
| `Z` | Right soft key |
| `S` | `*` |
| `A` | `#` |
| `Enter` | OK |

Each guest key has exactly one host key. `W` and right Shift are unbound, and
the numpad `*` and `/` keys are no longer used; there are no alias keys.

RetroArch's default keyboard-to-RetroPad bindings agree with this table:
`X`→A→left soft, `Z`→B→right soft, `S`→X→`*`, `A`→Y→`#`, `Q`→L (unused on
its own), `Enter`→Start→OK, and the arrow keys→D-pad. Because both routes
produce the same guest key, one physical key never fires two different guest
keys and no conflict resolution is needed. RetroPad, keyboard and the
on-screen keypad combine as a logical OR per guest key.

## Core Options

Quick Menu → Core Options exposes:

- **Audio Volume** (100 down to 0 in ten steps). Applies immediately — no
  reset needed — and scales every decoded format (MIDI, WAV, MP3, AMR).
  The application's own volume command (`platEx` 1302) writes into the
  same control.
- **Resolution** (`Auto` plus 240×320, 240×400, 320×480, 480×800, 320×240).
  `Auto` keeps the package's resolution-database entry or the 240×320
  default. Because applications cache the screen size at boot, an explicit
  size takes effect after a content reset.
- **Virtual Phone Keypad** (`disabled` | `enabled`, default `disabled`).
  When enabled, the core presents a phone keypad around the guest screen —
  a 3×7 dock below in portrait, or two 3×4 side rails flanking a centred
  guest in landscape — and grows the presented geometry to fit it. The layout
  follows the host display orientation reported by the frontend through the
  private environment command `RETRO_ENVIRONMENT_GET_HOST_ORIENTATION`
  (`0x20001`), falling back to the guest screen orientation when the frontend
  does not report it. The keypad covers all guest keys — left/right soft, OK,
  four directions, digits 0–9, `*`, and `#`. The two outer cells of the down
  row render a green answer and a red hang-up handset key; the guest has no
  call or hang-up key codes, so both are decorative and never emit a key. A
  pointer press inside the keypad writes the guest key and suppresses the
  touch; a drag moves the press between keys; a release lifts it. Pointer
  input over the guest screen keeps working normally. Disabling it restores
  the previous geometry.

## Save States and Save Data

The core supports libretro save states (`retro_serialize` /
`retro_unserialize`): a snapshot is bound to the loaded content, so a
state saved for one application refuses to restore into another. Guest
files — game save data and settings — persist in the frontend's save
directory and reload with the content on the next run.

## Planned Features

- Core options
- Guest memory exposure
