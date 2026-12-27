# MrpEmu — A mythroad/MRP application emulator written in Rust

<p align="center">
  <img src="res/logo-banner.png" alt="MrpEmu" width="600">
</p>

<p align="center">
  <a href="https://aloyshf.github.io/MrpEmu/"><img src="https://img.shields.io/badge/Website-MrpEmu-7C5CFF?logo=githubpages&logoColor=white" alt="Website"></a>
  <a href="https://github.com/AloysHF/MrpEmu/actions/workflows/ci.yml"><img src="https://github.com/AloysHF/MrpEmu/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://git.libretro.com/libretro/mrpemu/-/pipelines"><img src="https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fgit.libretro.com%2Fapi%2Fv4%2Fprojects%2Flibretro%252Fmrpemu%2Fpipelines%3Fref%3Dmaster%26per_page%3D1&query=%24%5B0%5D.status&label=Pipeline%20Status&logo=gitlab&cacheSeconds=300" alt="Gitlab Pipeline Status" ></a>
  <a href="https://github.com/AloysHF/MrpEmu/releases/latest"><img src="https://img.shields.io/github/v/release/AloysHF/MrpEmu" alt="Release"></a>
  <a href="https://github.com/AloysHF/MrpEmu/releases"><img src="https://img.shields.io/github/downloads/AloysHF/MrpEmu/total" alt="Downloads"></a>
  <a href="https://sonarcloud.io/dashboard?id=AloysHF_MrpEmu"><img src="https://sonarcloud.io/api/project_badges/measure?project=AloysHF_MrpEmu&metric=alert_status" alt="Quality Gate Status"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-GPL%203.0-blue.svg" alt="License: GPL 3.0"></a>
  <a href="https://discord.gg/E4SQjXUkZy"><img src="https://img.shields.io/badge/Discord-Join%20Us-5865F2?logo=discord&logoColor=white" alt="Discord"></a>
  <a href="https://qm.qq.com/q/LAO7DKAWUC"><img src="https://img.shields.io/badge/QQ%E7%BE%A4-Join%20Us-12B7F5?logo=tencent-qq&logoColor=white" alt="QQ Group"></a>
</p>

MrpEmu is a pure-Rust high-level emulator for the mythroad (MRP) application
platform — the download-and-run ecosystem that Sky-mobi operated on MTK-based
feature phones. Applications ship as `.mrp` packages containing MiniJ VM
bytecode plus optional native (`ext`) ARM libraries, run on 240×320 RGB565
screens, and store their text in GBK. MrpEmu runs them on the desktop, in
RetroArch, and in the browser.

## Features

- **`.mrp` package parsing** — header metadata, file list, and gzip members, with GBK text decoding
- **Application execution** — MiniJ interpretation, an ARM/Thumb interpreter, and high-level phone-service implementations
- **Resolution database** — 240×320 RGB565 by default, with a checksum-keyed database restoring known builds' original sizes and a `--resolution` / Resolution core option override; package and folder names never influence screen size, and both frontends run at 30 fps
- **Input** — feature-phone keypad model with `--remap`, physical gamepad, and an on-screen virtual keypad that docks below in portrait or forms side rails in landscape
- **Guest storage** — in-memory filesystem for packaged, session-created, and RAM-package files, with per-game file persistence and versioned, checksummed save states
- **Offline network simulation** — platform network calls are answered locally and never open an external connection; mounting real plugins through the system directory avoids the download entirely
- **Shared audio and volume** — Standard MIDI Files, PCM WAV, MP3, and AMR-NB across all builds, with live `--volume` / Audio Volume scaling
- **Three frontends** — standalone `mrpemu` desktop binary (minifb), `mrpemu_libretro` core, and a WebAssembly [browser player](https://AloysHF.github.io/MrpEmu/play.html) that keeps files local

## Quick Start

Requires [Rust](https://www.rust-lang.org/tools/install) (stable). Application packages are not included; supply legally obtained `.mrp` files separately.

```bash
cargo build -p mrpemu --release
target/release/mrpemu path/to/app.mrp
```

- **Desktop**: [Standalone Emulator](docs/Standalone-Emulator.md) — options, key mappings, virtual keypad, and headless screenshots
- **RetroArch**: [RetroArch Core](docs/RetroArch-Core.md) — installation, core options, and RetroPad mapping
- **Browser**: [EmulatorJS Core](docs/EmulatorJS-Core.md) — online player and self-hosting

## Documentation

- [Architecture](docs/architecture.md) — workspace layout, platform background, MiniJ/`mrc_` bridges, and implementation status
- [MRP Application Format](docs/Mrp-Format.md) — package layout and GBK text encoding
- [Game Compatibility](docs/Game-Compatibility.md) — verification criteria and the 105-title hot-game gallery
- [Standalone Emulator](docs/Standalone-Emulator.md) and [RetroArch Core](docs/RetroArch-Core.md)
- Libretro cores: [Android](docs/Android-Libretro-Core.md), [iOS](docs/iOS-Libretro-Core.md), [PS Vita](docs/PSV-Libretro-Core.md), [Switch](docs/Switch-Libretro-Core.md), [EmulatorJS](docs/EmulatorJS-Core.md)
- [Contributing](docs/CONTRIBUTING.md) and [Release Process](docs/Release-Process.md)

## License

This project is licensed under the [GNU General Public License v3.0 or later](LICENSE) (GPL-3.0-or-later).
