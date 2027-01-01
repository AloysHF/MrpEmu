# Standalone Emulator

This guide covers building and running the standalone `mrpemu` desktop
frontend, its command-line options, and the key mappings.

> **Status: experimental.** The frontend runs MRP applications and displays
> their RGB565 frames. See [Application Compatibility](Game-Compatibility.md)
> for the verification criteria.

## Supported Platforms

The frontend is built on minifb and targets the desktop platforms:

| Platform | Architecture |
|----------|-------------|
| Windows | x86_64 |
| macOS | x86_64, aarch64 |
| Linux | x86_64, aarch64 |

## Installation

Download a binary from the
[Releases](https://github.com/AloysHF/MrpEmu/releases) page when available, or
build from source:

```bash
cargo build -p mrpemu --release
```

The binary is produced at `target/release/mrpemu` (`.exe` on Windows).

## GUI launcher

Starting `mrpemu` with **no arguments** opens a launcher window instead of
printing a CLI error. It lets you pick an `.mrp` application package and an
optional system directory, and spawns the same executable with explicit CLI
arguments. Dropping a file sets the application; dropping a folder sets the
system directory.

The launcher shows the equivalent command line (`mrpemu.exe …`) live as you
edit the form, with a copy button for pasting into a terminal. An optional
extra-arguments field appends additional CLI flags (for example
`--virtual-keypad`) to both the preview and the launched process. The
`添加参数` list is generated from the real `mrpemu` CLI definition, so every
available option is listed with its Chinese description, value placeholder and
default; clicking an entry inserts it. Typing `--` shows matching completions,
and the field checks the input live: unknown options, missing values, values
already set by the form (`--system-dir`), duplicates and stray positional
arguments are reported and block launching until fixed.

The system directory is optional and holds Mythroad device files such as
plugins (`plugins/`) and fonts (`system/`). Leaving the field empty passes no
`--system-dir`, so the emulator looks beside the application package and uses
its built-in fallback resources; a non-empty path that does not exist blocks
launching.

Passing **any** argument — including `--help`, `--version`, a game path, or a
headless flag — bypasses the launcher and keeps the command-line behaviour
described below. The launcher remembers recent applications and the last system
directory in the platform config directory (`%APPDATA%\mrpemu` on Windows,
`~/Library/Application Support/mrpemu` on macOS, `$XDG_CONFIG_HOME/mrpemu` or
`~/.config/mrpemu` on Linux). Child output goes to
`%TEMP%\mrpemu-last-launch.log` and its tail is shown if the emulator exits
with an error. When started by double-click on Windows, the short-lived
console window is hidden; a terminal you opened yourself stays open.

The launcher UI lives in the shared
[`emu-shell`](https://github.com/AloysHF/emu-shell) crate so future emulator
projects can reuse the same shell instead of copying the window code.

## Synopsis

```text
mrpemu [OPTIONS] <MRP_PATH>
```

## Options

| Option | Value | Description |
|---|---|---|
| `<MRP_PATH>` | path | *required* — path to the `.mrp` application package. |
| `--scale <SCALE>` | positive integer | Window scale factor applied to the guest framebuffer. Defaults to 1 (native pixels). |
| `--system-dir <DIR>` | path | Root directory for optional Mythroad device files. Defaults to the package's parent directory. |
| `--resolution <auto\|WxH>` | text | Simulated screen size. `auto` (default) uses the shipped resolution database for known builds and 240×320 otherwise; `320x480` style values override it for this run. |
| `--headless` | flag | Run without opening a window, then exit. |
| `--frames <COUNT>` | integer | Number of frames to run in headless mode. Defaults to 60. |
| `--instruction-limit <COUNT>` | integer | Total guest instruction budget for boot and headless frames; `0` is unlimited. Defaults to 512000000. Ignored in windowed mode. |
| `-S, --screenshot <PATH>` | path | Save a PNG of the presented frame and exit. Implies headless. |
| `--screenshot-frames <COUNT>` | integer | Number of frames to run before capturing. Defaults to 200. |
| `--press <FRAME:KEY>` | text | Scripted key press at an exact frame; repeatable. Headless and screenshot runs only. |
| `--virtual-keypad` | flag | Show an interactive phone keypad around the game screen: a dock below in portrait, or side rails in landscape. The window grows to fit it and clicks in the keypad press the guest keys. |
| `--remap <GUEST_KEY:KEY>` | `GUEST_KEY:KEY` | Remap a guest key to a host key. Repeatable. |
| `--volume <0-100>` | integer | Playback volume in percent. Defaults to 100; values above 100 fail the parse. |
| `--persist-dir <DIR>` | path | Directory where guest-created files persist between runs. Loaded before the first frame and flushed when the run ends. |
| `--load-state <PATH>` | path | Restore a machine snapshot before the first frame. The snapshot must have been saved for this package. |
| `--save-state <PATH>` | path | Write a machine snapshot when the run ends (after the last frame or when the window closes). |
| `-v, --verbose` | flag | Enable debug logging. |

Applications that need Mythroad plugins (payment, Flash engine) download
them through the store endpoint when the plugin is absent; the offline
network simulator answers that download locally. Mounting the real plugins
with `--system-dir` (the layout described below) skips the download and is
the recommended setup for engine plugins.
The screen defaults to 240×320. Known package builds are listed in the
core's resolution database (keyed by content checksum) and boot at their
original size; `--resolution` forces a size for this run. File and folder
names are never used to guess a resolution.

## Loading Applications

```bash
# Load an application at its original screen size
mrpemu path/to/app.mrp --scale 1

# Open a 2x window (480×640 for a 240×320 guest)
mrpemu path/to/app.mrp --scale 2

# Force a screen size for this run
mrpemu path/to/app.mrp --resolution 320x480

# Or straight from a source checkout
cargo run --release -p mrpemu -- path/to/app.mrp
```

### Optional device files

Some packages expect a platform plugin, such as the Flash player. Place
your device files under `--system-dir` with this layout. Missing files
are skipped. The emulator supplies fallback bitmap fonts and the GB12
font's companion file.

```text
plugins/flaengine.mrp
plugins/netpay.mrp
system/gb12.uc2
system/gb12_uc2.adl
system/gb16.uc2
```

## Headless capture

A headless run uses a fixed 30 Hz guest clock, so a given package and press
schedule produce the same frame sequence on every machine. Each `--press`
fires one key-down edge and one key-up edge on consecutive frames:

```bash
# Run 120 frames without a window
mrpemu path/to/app.mrp --headless --frames 120

# Save progress across runs: guest files persist and the state can resume
mrpemu path/to/app.mrp --persist-dir saves/ --save-state state.bin
mrpemu path/to/app.mrp --persist-dir saves/ --load-state state.bin

# Capture the frame after 200 scripted frames and two key presses
mrpemu path/to/app.mrp -S shot.png --screenshot-frames 200 \
  --press 30:lsk --press 65:ok
```

Accepted key names are `up`, `down`, `left`, `right`, `ok` (also `enter`,
`confirm`), `lsk` (also `leftsoft`), `rsk` (also `rightsoft`), `0`-`9`,
`star`, and `pound`. Invalid specifications are rejected before the guest
starts. Screenshot runs log `frame nonzero=N colors=C`; the batch script
parses this line to distinguish a rendered frame from a blank one.

To capture a whole corpus:

```powershell
scripts/batch-screenshots.ps1 -GameDirectory path/to/mrp-games
```

The script accepts `-Frames`, `-InstructionLimit`, `-Binary`,
`-OutputDirectory` (default `docs/images`), `-SystemDirectory` and a
repeatable `-Press` schedule. `-Press 30:lsk,60:lsk,90:lsk` applies those
presses to every package; without it, captures are idle. It builds the
release binary when `-Binary` is omitted. Duplicate base names get a
numeric suffix; games under an `A`/`B`/`C` group directory are written to
the matching subdirectory. Per-title frame counts and press sequences can
be added to the `$recipes` table (an empty `Press` array opts a title out
of the global schedule) after the sequence is verified in
[Application Compatibility](Game-Compatibility.md).

## Controls

Use the left mouse button to tap or drag in touchscreen applications.
The desktop keyboard maps to the phone keypad as follows.

| Phone input | Keyboard |
| --- | --- |
| Direction pad | Arrow keys |
| OK / confirm | Enter |
| Left soft key | X |
| Right soft key | Z |
| `*` | S |
| `#` | A |
| Digits | 0–9 |
| Exit | Escape |

Each guest key has exactly one keyboard key. `W`, right Shift, and the
numpad `*` and `/` keys are unbound; there are no alias keys.

When an application opens a text editor, type with the desktop keyboard.
Use Backspace to erase, Enter to confirm, and Escape to cancel.

The `--remap` option rebinds a guest key to any host key using
`GUEST_KEY:KEY` syntax. Guest key names are `0`–`9`, `q` (left soft key),
`e` (right soft key), `enter` (OK), `left`, `right`, `up`, `down`, `n`
(`*`), and `m` (`#`); host keys use names such as `space`, `x`, `f1`, or
`backspace`. Escape is always reserved for exiting:

```bash
# Confirm with Space instead of Enter
mrpemu path/to/app.mrp --remap enter:space

# Move the direction keys to IJKL and confirm with Space
mrpemu path/to/app.mrp --remap up:i --remap down:k --remap left:j --remap right:l --remap enter:space
```

A connected physical gamepad uses the same RetroPad layout as the libretro
core. Keyboard, gamepad and the optional virtual keypad combine as a logical OR
per guest key:

| Phone input | RetroPad |
| --- | --- |
| Direction pad | D-pad, left/right sticks |
| OK / confirm | Start |
| Left soft key | A (South) |
| Right soft key | B (East) |
| `*` | X (North) |
| `#` | Y (West) |
| Digits 0–9 | Hold L3 (left stick click) + D-pad/sticks (1–4 up, down, left, right), A/B/X/Y (5–8), Start (9), L (0) |

L3 is a pure modifier: while held, the normal pad keys are suppressed and the
chords type the numeric keypad; L3 alone sends no key. L is only used for `0`
inside the number layer. R, Select, L2, R2, and R3 are unused and have no
alias mappings.

### Virtual keypad

`--virtual-keypad` draws a phone-shaped keypad around the game screen,
leaving the guest framebuffer untouched. The layout follows the guest screen
orientation: a portrait screen keeps a 3×7 dock below the game, while a
landscape screen splits the keys into two 3×4 side rails flanking the centred
guest — directions, soft keys and OK on the left, the T9 digit pad plus `*`
and `#` on the right. Each rail is vertically centred, and the two outer
cells of the down row render decorative green answer and red hang-up handset
keys; the guest has no such key codes, so they never emit a key. The window
grows to fit the keypad area.

The portrait keypad is a 3-column grid:

| Row | Keys |
| --- | --- |
| 1 | Left soft / Up / Right soft |
| 2 | Left / OK / Right |
| 3 | Answer / Down / Hang-up |
| 4 | 1 / 2 / 3 |
| 5 | 4 / 5 / 6 |
| 6 | 7 / 8 / 9 |
| 7 | `*` / 0 / `#` |

Clicking a key presses the same guest key as the keyboard, holding keeps it
down, dragging to another key releases the first and presses the second, and
releasing the mouse releases the key. Clicks inside the keypad — including
the gaps between keys — are consumed by the keypad and never forwarded as
guest touches. Screenshots taken with `--screenshot` include the keypad.

The RetroArch core uses its own input path; see the
[RetroArch Core](RetroArch-Core.md) guide.

The window displays the emulated framebuffer at the chosen scale. If all boot
paths fail, the desktop process reports a startup error for the package.
