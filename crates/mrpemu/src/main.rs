//! MrpEmu standalone desktop frontend.
//!
//! Loads a `.mrp` application package and displays the emulated phone
//! screen in a minifb window. A headless mode with scripted key presses
//! drives deterministic screenshot capture (`scripts/batch-screenshots.ps1`).

use anyhow::{bail, Context, Result};
use clap::Parser;
use minifb::{InputCallback, Key, KeyRepeat, MouseButton, MouseMode, Window, WindowOptions};
use std::cell::RefCell;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

mod audio;
mod launcher;

use mrpemu_core::cfunction::{reset_instruction_counter, set_instruction_budget};
use mrpemu_core::emulator::FRAME_RATE;
use mrpemu_core::save_state;
use mrpemu_core::virtual_keypad::{self, KeypadHold, Layout};

mod gamepad;
mod input;
use input::{KeyboardMapper, RemapSpec};
use mrpemu_core::{MrpKey, MrpMachine};

/// Guest instruction budget shared by boot and all headless frames. Matches
/// the corpus gate so a stuck title is bounded instead of hanging a batch.
const HEADLESS_INSTRUCTION_BUDGET: u64 = 512_000_000;

/// MrpEmu — Sky-mobi mythroad (MRP) feature-phone application emulator.
#[derive(Debug, Parser)]
#[command(name = "mrpemu", version, about)]
struct Args {
    /// Path to the `.mrp` application package to run.
    mrp_path: PathBuf,

    /// Positive integer window scale factor applied to the phone screen.
    /// Defaults to 1 (native guest pixels).
    #[arg(long, default_value_t = 1, value_parser = clap::value_parser!(u32).range(1..))]
    scale: u32,

    /// Directory with optional Mythroad system files and plugins.
    #[arg(long)]
    system_dir: Option<PathBuf>,

    /// Simulated screen resolution: `auto` (the resolution database, or the
    /// 240x320 default) or `WIDTHxHEIGHT` such as `320x480`. Overrides the
    /// package's database entry for this run.
    #[arg(long, default_value = "auto")]
    resolution: ResolutionArg,

    /// Run without opening a window.
    #[arg(long)]
    headless: bool,

    /// Number of frames to run in headless mode.
    #[arg(long, default_value_t = 60)]
    frames: u32,

    /// Total guest instruction budget for boot and headless frames; 0 is
    /// unlimited. Only applied to headless and screenshot runs.
    #[arg(long, default_value_t = HEADLESS_INSTRUCTION_BUDGET)]
    instruction_limit: u64,

    /// Save a PNG of the presented frame and exit (implies headless).
    #[arg(short = 'S', long, value_name = "PATH")]
    screenshot: Option<PathBuf>,

    /// Number of frames to run before taking a screenshot.
    #[arg(long, default_value_t = 200)]
    screenshot_frames: u32,

    /// Playback volume in percent (0-100). Defaults to 100.
    #[arg(long, default_value_t = 100, value_parser = clap::value_parser!(u32).range(0..=100))]
    volume: u32,

    /// Directory where guest-created files persist between runs. Loaded
    /// before the first frame and flushed when the run ends.
    #[arg(long)]
    persist_dir: Option<PathBuf>,

    /// Restore a machine snapshot before the first frame. The snapshot must
    /// have been saved for this package.
    #[arg(long)]
    load_state: Option<PathBuf>,

    /// Write a machine snapshot when the run ends (after the last frame or
    /// when the window closes).
    #[arg(long)]
    save_state: Option<PathBuf>,

    /// Scripted phone key press at an exact frame, `frame:key`. Repeatable.
    /// Keys: up, down, left, right, ok, lsk, rsk, 0-9, star, pound.
    /// Headless and screenshot runs only.
    #[arg(long)]
    press: Vec<String>,

    /// Show an interactive phone keypad below the game screen.
    #[arg(long)]
    virtual_keypad: bool,

    /// Remap a guest key in GUEST_KEY:KEY format.
    #[arg(long = "remap", value_name = "GUEST_KEY:KEY")]
    remappings: Vec<RemapSpec>,

    /// Enable debug logging.
    #[arg(short, long)]
    verbose: bool,
}

/// One scripted press: fire the key at `frame`, held for two guest frames.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Press {
    frame: u32,
    key: MrpKey,
}

/// Maps a documented press name to the guest key model.
fn parse_key(name: &str) -> Option<MrpKey> {
    let key = match name.trim().to_ascii_lowercase().as_str() {
        "up" => MrpKey::Up,
        "down" => MrpKey::Down,
        "left" => MrpKey::Left,
        "right" => MrpKey::Right,
        "ok" | "enter" | "confirm" => MrpKey::Ok,
        "lsk" | "leftsoft" | "softleft" => MrpKey::LeftSoft,
        "rsk" | "rightsoft" | "softright" => MrpKey::RightSoft,
        "star" | "*" => MrpKey::Star,
        "pound" | "#" | "hash" => MrpKey::Pound,
        "0" => MrpKey::Num0,
        "1" => MrpKey::Num1,
        "2" => MrpKey::Num2,
        "3" => MrpKey::Num3,
        "4" => MrpKey::Num4,
        "5" => MrpKey::Num5,
        "6" => MrpKey::Num6,
        "7" => MrpKey::Num7,
        "8" => MrpKey::Num8,
        "9" => MrpKey::Num9,
        _ => return None,
    };
    Some(key)
}

/// Parses and sorts `frame:key` specifications into a deterministic schedule.
fn parse_presses(specs: &[String]) -> Result<Vec<Press>> {
    let mut schedule = specs
        .iter()
        .map(|spec| {
            let (frame, key) = spec
                .split_once(':')
                .with_context(|| format!("--press wants frame:key, got {spec:?}"))?;
            let frame = frame
                .trim()
                .parse()
                .with_context(|| format!("bad frame in {spec:?}"))?;
            let key =
                parse_key(key).with_context(|| format!("unknown key in {spec:?}; see --help"))?;
            Ok(Press { frame, key })
        })
        .collect::<Result<Vec<_>>>()?;
    schedule.sort_by_key(|press| press.frame);
    Ok(schedule)
}

#[derive(Clone, Default)]
struct WindowText(Rc<RefCell<String>>);

impl InputCallback for WindowText {
    fn add_char(&mut self, codepoint: u32) {
        if let Some(ch) = char::from_u32(codepoint) {
            self.0.borrow_mut().push(ch);
        }
    }
}

/// Expands one RGB565 pixel to 8-bit RGB for PNG output.
fn rgb565_to_rgb8(pixel: u16) -> [u8; 3] {
    let r = (pixel >> 11) & 0x1F;
    let g = (pixel >> 5) & 0x3F;
    let b = pixel & 0x1F;
    [
        ((r << 3) | (r >> 2)) as u8,
        ((g << 2) | (g >> 4)) as u8,
        ((b << 3) | (b >> 2)) as u8,
    ]
}

/// Expands an RGB565 pixel to the 0RGB u32 format minifb expects.
fn rgb565_to_0rgb(pixel: u16) -> u32 {
    let [r, g, b] = rgb565_to_rgb8(pixel);
    0xFF00_0000 | (u32::from(r) << 16) | (u32::from(g) << 8) | u32::from(b)
}

/// Presented canvas size: guest size, or the guest plus the keypad dock
/// (portrait) / side rails (landscape).
fn canvas_size(guest_width: u32, guest_height: u32, virtual_keypad: bool) -> (u32, u32) {
    if !virtual_keypad {
        return (guest_width, guest_height);
    }
    if guest_width > guest_height {
        (
            Layout::canvas_width(guest_width, guest_height),
            guest_height,
        )
    } else {
        (
            guest_width,
            Layout::canvas_height(guest_width, guest_height),
        )
    }
}

/// Compose the guest frame into a canvas-sized RGB565 buffer at the layout's
/// guest origin, leaving the keypad area black for [`virtual_keypad::draw`].
fn compose_frame(
    guest_pixels: &[u16],
    guest_width: u32,
    guest_height: u32,
    canvas_width: u32,
    canvas_height: u32,
) -> Vec<u16> {
    let mut frame = vec![0u16; (canvas_width as usize) * (canvas_height as usize)];
    let layout = Layout::new(guest_width, guest_height);
    let guest_x = layout.guest_x() as usize;
    let guest_y = layout.guest_y() as usize;
    for row in 0..guest_height as usize {
        let src = row * guest_width as usize;
        let dst = (row + guest_y) * canvas_width as usize + guest_x;
        frame[dst..dst + guest_width as usize]
            .copy_from_slice(&guest_pixels[src..src + guest_width as usize]);
    }
    frame
}

/// Loads optional device files from the explicit or content-relative dir.
fn load_device_files(machine: &mut MrpMachine, args: &Args) {
    if let Some(directory) = args
        .system_dir
        .as_deref()
        .or_else(|| args.mrp_path.parent())
    {
        for &name in mrpemu_core::vfs::DEVICE_FILES {
            if let Ok(data) = std::fs::read(directory.join(name)) {
                machine.vfs_mut().write(name, data);
            }
        }
    }
}

/// Runs a fixed-clock frame sequence with the scripted presses. Each press
/// consumes two frames (press, then release) so the guest observes both edges.
fn run_scripted_frames(
    machine: &mut MrpMachine,
    presses: &[Press],
    frames: u32,
    package: &Path,
) -> Result<u32> {
    let total = presses
        .last()
        .map_or(frames, |press| frames.max(press.frame.saturating_add(2)));
    let frame_duration = Duration::from_secs_f64(1.0 / FRAME_RATE);
    let mut elapsed = Duration::ZERO;
    let mut next = 0usize;
    let mut frame = 0u32;
    while frame < total {
        if next < presses.len() && presses[next].frame <= frame {
            let press = presses[next];
            next += 1;
            machine.input_mut().press(press.key);
            machine.run_frame_at(elapsed);
            elapsed += frame_duration;
            machine.input_mut().release(press.key);
            machine.run_frame_at(elapsed);
            elapsed += frame_duration;
            log::debug!("frame {frame} press {:?}", press.key);
            frame += 2;
        } else {
            machine.run_frame_at(elapsed);
            elapsed += frame_duration;
            frame += 1;
        }
        if let Some(error) = machine.boot_error() {
            bail!("failed to start {}: {error}", package.display());
        }
    }
    Ok(frame)
}

/// Captures the presented frame as a PNG with the frame statistics the batch
/// script parses (`frame nonzero=N colors=N`).
fn capture_screenshot(
    machine: &mut MrpMachine,
    presses: &[Press],
    frames: u32,
    path: &Path,
    package: &Path,
    virtual_keypad: bool,
) -> Result<()> {
    run_scripted_frames(machine, presses, frames, package)?;

    let (width, height) = (
        u32::from(machine.screen().width()),
        u32::from(machine.screen().height()),
    );
    let pixels = machine.screen().pixels();
    let colors: HashSet<u16> = pixels.iter().copied().collect();
    if colors.len() <= 1 {
        bail!("guest did not render a screenshot within {frames} frames");
    }
    let nonzero = pixels.iter().filter(|&&pixel| pixel != 0).count();
    log::info!("frame nonzero={nonzero} colors={}", colors.len());

    // When the keypad is enabled, present the guest frame inside the keypad
    // canvas (dock below in portrait, side rails in landscape) so the
    // screenshot shows the same image a user sees in the window.
    let (canvas_width, canvas_height) = canvas_size(width, height, virtual_keypad);
    let frame = if virtual_keypad {
        let mut frame = compose_frame(pixels, width, height, canvas_width, canvas_height);
        virtual_keypad::draw(&mut frame, canvas_width, canvas_height, width, height, None);
        frame
    } else {
        pixels.to_vec()
    };

    let rgb: Vec<u8> = frame
        .iter()
        .flat_map(|&pixel| rgb565_to_rgb8(pixel))
        .collect();
    image::save_buffer(
        path,
        &rgb,
        canvas_width,
        canvas_height,
        image::ColorType::Rgb8,
    )
    .with_context(|| format!("failed to save screenshot: {}", path.display()))?;
    log::info!("Screenshot saved to: {}", path.display());
    Ok(())
}

/// Command-line resolution value: `auto` or an explicit size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ResolutionArg(Option<(u16, u16)>);

impl std::str::FromStr for ResolutionArg {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        parse_resolution_arg(value).map(Self)
    }
}

/// Parses `auto` or `WIDTHxHEIGHT` (also accepting the multiplication sign).
fn parse_resolution_arg(value: &str) -> Result<Option<(u16, u16)>, String> {
    let value = value.trim();
    if value.eq_ignore_ascii_case("auto") {
        return Ok(None);
    }
    let normalized = value.replace(['×', 'x', 'X', '*'], " ");
    let mut parts = normalized.split_whitespace();
    let (Some(width), Some(height), None) = (parts.next(), parts.next(), parts.next()) else {
        return Err(format!("expected `auto` or WIDTHxHEIGHT, got {value:?}"));
    };
    let width: u16 = width
        .parse()
        .map_err(|_| format!("bad width in {value:?}"))?;
    let height: u16 = height
        .parse()
        .map_err(|_| format!("bad height in {value:?}"))?;
    if width < 64 || height < 64 || width > 1024 || height > 1024 {
        return Err(format!("resolution {value:?} is outside 64..=1024"));
    }
    Ok(Some((width, height)))
}

/// Runs the end-of-run work shared by every mode: snapshot writing and
/// persistence flush.
fn finish_run(machine: &mut MrpMachine, args: &Args) -> Result<()> {
    if let Some(path) = &args.save_state {
        let mut buffer = vec![0u8; save_state::SERIALIZED_SIZE];
        save_state::encode_machine(machine, &mut buffer)
            .map_err(|error| anyhow::anyhow!("failed to encode save state: {error}"))?;
        let len = save_state::snapshot_len(&buffer)
            .map_err(|error| anyhow::anyhow!("bad snapshot: {error}"))?;
        std::fs::write(path, &buffer[..len])
            .with_context(|| format!("failed to write {}", path.display()))?;
        log::info!("save state written to {} ({} bytes)", path.display(), len);
    }
    if args.persist_dir.is_some() {
        match machine.flush_persistence() {
            Ok(count) if count > 0 => log::info!("persistence: flushed {count} files"),
            Ok(_) => {}
            Err(error) => log::warn!("persistence: flush failed: {error}"),
        }
    }
    Ok(())
}

fn main() -> Result<()> {
    // Bare executable (for example a Windows double-click) opens the shared
    // launcher instead of printing a CLI error into a console that vanishes.
    // Any argument keeps the existing command-line behaviour unchanged.
    if std::env::args_os().len() == 1 {
        return launcher::run();
    }
    run_cli()
}

fn run_cli() -> Result<()> {
    let args = Args::parse();
    let level = if args.verbose {
        log::LevelFilter::Debug
    } else {
        log::LevelFilter::Info
    };
    env_logger::Builder::new().filter_level(level).init();

    let presses = parse_presses(&args.press)?;
    let headless = args.headless || args.screenshot.is_some();
    if headless {
        set_instruction_budget(args.instruction_limit);
        reset_instruction_counter();
    }

    let mut machine = MrpMachine::from_path(&args.mrp_path)
        .with_context(|| format!("failed to load {}", args.mrp_path.display()))?;
    if let Some((width, height)) = args.resolution.0 {
        machine.set_resolution(width, height);
    }
    log::info!(
        "screen: {}x{}",
        machine.screen().width(),
        machine.screen().height()
    );
    load_device_files(&mut machine, &args);
    if let Some(state_path) = &args.load_state {
        let data = std::fs::read(state_path)
            .with_context(|| format!("failed to read {}", state_path.display()))?;
        let restored = save_state::decode_machine(&data, save_state::content_crc32(&machine))
            .map_err(|error| {
                anyhow::anyhow!("failed to restore {}: {error}", state_path.display())
            })?;
        machine = restored;
        log::info!("restored save state from {}", state_path.display());
    }
    machine.set_volume(args.volume);
    log::info!("playback volume: {}%", args.volume);
    if let Some(dir) = &args.persist_dir {
        machine.set_persist_dir(dir);
        log::info!("persistence directory: {}", dir.display());
    }
    log::info!(
        "loaded {:?} (internal name {:?}, app id {})",
        machine.header().display_name,
        machine.header().internal_name,
        machine.header().app_id
    );

    if let Some(path) = &args.screenshot {
        capture_screenshot(
            &mut machine,
            &presses,
            args.screenshot_frames,
            path,
            &args.mrp_path,
            args.virtual_keypad,
        )?;
        return finish_run(&mut machine, &args);
    }

    if args.headless {
        let frames = run_scripted_frames(&mut machine, &presses, args.frames, &args.mrp_path)?;
        log::info!("Headless run completed: {frames} frames");
        return finish_run(&mut machine, &args);
    }

    // Audio output: open the default device and hand the sink to the core.
    let _audio_stream = match audio::open() {
        Ok((player, stream)) => {
            machine.set_audio_sink(Box::new(player));
            Some(stream)
        }
        Err(error) => {
            log::warn!("audio disabled: {error:#}");
            None
        }
    };

    let (guest_width, guest_height) = (
        u32::from(machine.screen().width()),
        u32::from(machine.screen().height()),
    );
    let (canvas_width, canvas_height) = canvas_size(guest_width, guest_height, args.virtual_keypad);
    let (canvas_width, canvas_height) = (canvas_width as usize, canvas_height as usize);
    let scale = args.scale as usize;
    let mut window = Window::new(
        &format!("MrpEmu — {}", machine.header().display_name),
        canvas_width * scale,
        canvas_height * scale,
        WindowOptions::default(),
    )
    .context("failed to open window")?;
    window.set_target_fps(FRAME_RATE as usize);
    let window_text = WindowText::default();
    window.set_input_callback(Box::new(window_text.clone()));
    let mut buffer = vec![0; canvas_width * canvas_height];
    let frame_duration = Duration::from_secs_f64(1.0 / FRAME_RATE);
    let mut elapsed = Duration::ZERO;
    let mut keypad_hold = KeypadHold::default();
    let keyboard = KeyboardMapper::new(&args.remappings);
    let mut gamepad = gamepad::GamepadMapper::new();

    while window.is_open() {
        let editing = machine.is_editing();
        let escape = window.is_key_down(Key::Escape);
        if escape && !editing {
            break;
        }
        let text = std::mem::take(&mut *window_text.0.borrow_mut());
        if editing {
            machine.type_edit_text(&text);
            if window.is_key_pressed(Key::Backspace, KeyRepeat::Yes) {
                machine.backspace_edit_text();
            }
        }
        let held = keyboard.pressed_keys(|key| window.is_key_down(key));
        let pad_keys = gamepad.pressed_keys();
        for guest in input::ALL_GUEST_KEYS {
            let kb = held.contains(&guest);
            let pad = pad_keys.contains(&guest);
            let pressed = if editing && guest == MrpKey::RightSoft {
                escape
            } else if editing {
                guest == MrpKey::Ok && (kb || pad)
            } else {
                kb || pad
            };
            if pressed {
                machine.input_mut().press(guest);
            } else {
                machine.input_mut().release(guest);
            }
        }

        // The pointer drives either the on-screen keypad (dock below or side
        // rails around the guest screen) or a guest touch (over the guest
        // view), never both in one frame.
        let mouse = window.get_unscaled_mouse_pos(MouseMode::Clamp);
        let down = window.is_active() && window.get_mouse_down(MouseButton::Left);
        let layout = Layout::new(guest_width, guest_height);
        if let Some((x, y)) = mouse {
            let canvas_x = (x as usize / scale).min(canvas_width - 1);
            let canvas_y = (y as usize / scale).min(canvas_height - 1);
            if args.virtual_keypad && layout.in_keypad_area(canvas_x as i32, canvas_y as i32) {
                let key = layout
                    .button_at(canvas_x as i32, canvas_y as i32)
                    .map(|button| button.key);
                keypad_hold.set(if down { key } else { None });
                // Clicks in the keypad area, including the gaps between
                // buttons, are keypad input and never leak through as guest
                // touches.
                machine.input_mut().release_touch();
            } else {
                keypad_hold.clear();
                let (guest_x, guest_y) = if args.virtual_keypad {
                    (layout.guest_x(), layout.guest_y())
                } else {
                    (0, 0)
                };
                let touch_x = (canvas_x as i32 - guest_x).clamp(0, guest_width as i32 - 1) as u16;
                let touch_y = (canvas_y as i32 - guest_y).clamp(0, guest_height as i32 - 1) as u16;
                machine.input_mut().set_touch(touch_x, touch_y, down);
            }
        } else {
            keypad_hold.clear();
            machine.input_mut().release_touch();
        }
        if let Some(key) = keypad_hold.held() {
            machine.input_mut().press(key);
        }

        machine.run_frame_at(elapsed);
        elapsed += frame_duration;
        if let Some(error) = machine.boot_error() {
            anyhow::bail!("failed to start {}: {error}", args.mrp_path.display());
        }

        let pixels = machine.screen().pixels();
        if args.virtual_keypad {
            let guest_x = layout.guest_x() as usize;
            let guest_y = layout.guest_y() as usize;
            buffer.fill(0);
            for row in 0..guest_height as usize {
                let src = row * guest_width as usize;
                let dst = (row + guest_y) * canvas_width + guest_x;
                buffer[dst..dst + guest_width as usize]
                    .copy_from_slice(&pixels[src..src + guest_width as usize]);
            }
            virtual_keypad::draw(
                &mut buffer,
                canvas_width as u32,
                canvas_height as u32,
                guest_width,
                guest_height,
                keypad_hold.held(),
            );
        } else {
            buffer[..(guest_width * guest_height) as usize].copy_from_slice(pixels);
        }
        let mut rgba = vec![0u32; canvas_width * canvas_height];
        for (output, &pixel) in rgba.iter_mut().zip(buffer.iter()) {
            *output = rgb565_to_0rgb(pixel);
        }
        window
            .update_with_buffer(&rgba, canvas_width, canvas_height)
            .context("failed to present frame")?;
    }

    finish_run(&mut machine, &args)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_game_path_and_defaults() {
        let args = Args::try_parse_from(["mrpemu", "game.mrp"]).unwrap();

        assert_eq!(args.mrp_path, PathBuf::from("game.mrp"));
        assert_eq!(args.scale, 1);
        assert_eq!(args.frames, 60);
        assert_eq!(args.screenshot_frames, 200);
        assert_eq!(args.instruction_limit, HEADLESS_INSTRUCTION_BUDGET);
        assert!(!args.headless);
        assert!(!args.verbose);
        assert!(!args.virtual_keypad);
        assert_eq!(args.volume, 100);
        assert_eq!(args.resolution.0, None);
        assert_eq!(
            Args::try_parse_from(["mrpemu", "game.mrp", "--resolution", "320x480"])
                .unwrap()
                .resolution
                .0,
            Some((320, 480))
        );
        assert_eq!(
            Args::try_parse_from(["mrpemu", "game.mrp", "--resolution", "240×400"])
                .unwrap()
                .resolution
                .0,
            Some((240, 400))
        );
        assert_eq!(
            Args::try_parse_from(["mrpemu", "game.mrp", "--resolution", "AUTO"])
                .unwrap()
                .resolution
                .0,
            None
        );
        assert!(Args::try_parse_from(["mrpemu", "game.mrp", "--resolution", "wide"]).is_err());
        assert!(Args::try_parse_from(["mrpemu", "game.mrp", "--resolution", "10x10"]).is_err());
        assert!(Args::try_parse_from(["mrpemu", "game.mrp", "--volume", "101"]).is_err());
        assert_eq!(
            Args::try_parse_from(["mrpemu", "game.mrp", "--volume", "35"])
                .unwrap()
                .volume,
            35
        );
        assert_eq!(args.persist_dir, None);
        assert_eq!(args.load_state, None);
        assert_eq!(args.save_state, None);
        assert!(Args::try_parse_from(["mrpemu"]).is_err());
    }

    #[test]
    fn parses_headless_screenshot_and_press_schedule() {
        let args = Args::try_parse_from([
            "mrpemu",
            "game.mrp",
            "--headless",
            "-S",
            "shot.png",
            "--screenshot-frames",
            "200",
            "--press",
            "30:lsk",
            "--press",
            "65:ok",
            "--instruction-limit",
            "0",
            "-v",
            "--virtual-keypad",
        ])
        .unwrap();

        assert!(args.headless);
        assert!(args.virtual_keypad);
        assert_eq!(args.screenshot, Some(PathBuf::from("shot.png")));
        assert_eq!(args.screenshot_frames, 200);
        assert_eq!(args.instruction_limit, 0);
        assert!(args.verbose);
        let presses = parse_presses(&args.press).unwrap();
        assert_eq!(
            presses,
            [
                Press {
                    frame: 30,
                    key: MrpKey::LeftSoft
                },
                Press {
                    frame: 65,
                    key: MrpKey::Ok
                },
            ]
        );
    }

    #[test]
    fn press_specs_are_sorted_and_validated() {
        let args =
            Args::try_parse_from(["mrpemu", "game.mrp", "--press", "90:9", "--press", "3:up"])
                .unwrap();
        assert_eq!(
            parse_presses(&args.press).unwrap(),
            [
                Press {
                    frame: 3,
                    key: MrpKey::Up
                },
                Press {
                    frame: 90,
                    key: MrpKey::Num9
                },
            ]
        );

        assert!(parse_presses(&["30".to_string()]).is_err());
        assert!(parse_presses(&["bad:ok".to_string()]).is_err());
        assert!(parse_presses(&["30:unknown".to_string()]).is_err());
    }

    #[test]
    fn parses_key_remappings() {
        let args = Args::try_parse_from([
            "mrpemu",
            "game.mrp",
            "--remap",
            "enter:space",
            "--remap",
            "up:w",
        ])
        .unwrap();

        assert_eq!(args.remappings.len(), 2);
        assert_eq!(args.remappings[0].to_string(), "enter:space");
    }

    #[test]
    fn rejects_invalid_key_remappings() {
        assert!(Args::try_parse_from(["mrpemu", "game.mrp", "--remap", "enter:escape"]).is_err());
    }

    #[test]
    fn rgb565_expands_to_primary_colors() {
        assert_eq!(rgb565_to_rgb8(0xF800), [255, 0, 0]);
        assert_eq!(rgb565_to_rgb8(0x07E0), [0, 255, 0]);
        assert_eq!(rgb565_to_rgb8(0x001F), [0, 0, 255]);
        assert_eq!(rgb565_to_0rgb(0xF800), 0xFFFF_0000);
    }
}
