//! Libretro core for the MrpEmu MRP emulator.
//!
//! Presents an RGB565 phone screen. RetroPad buttons drive the guest keypad,
//! and the frontend pointer drives a single touch on the screen.

#[cfg(feature = "libnx")]
mod newlib;
// Used by newlib.rs, and tested on the host
#[cfg_attr(not(feature = "libnx"), allow(dead_code))]
mod switch_dirent;
#[cfg(all(
    feature = "libnx",
    not(all(target_arch = "aarch64", target_os = "linux"))
))]
compile_error!("the libnx feature is only for the Switch build (aarch64-unknown-linux-gnu, see .gitlab-ci.yml)");

pub mod ffi;
mod options;

#[cfg(not(target_os = "emscripten"))]
use std::ffi::CString;
use std::{
    ffi::{c_char, c_void, CStr},
    path::PathBuf,
    ptr,
    sync::{Mutex, MutexGuard},
    time::Duration,
};

use ffi::*;
use mrpemu_core::audio::AudioPlayer;
use mrpemu_core::emulator::FRAME_RATE;
use mrpemu_core::save_state;
use mrpemu_core::virtual_keypad::{self, KeypadHold, KeypadOrientation, Layout};
use mrpemu_core::{MrpKey, MrpMachine};

const AUDIO_SAMPLE_RATE: u32 = 48_000;
const AUDIO_FRAMES_PER_RUN: usize = AUDIO_SAMPLE_RATE as usize / FRAME_RATE as usize;
const _: () = assert!(AUDIO_FRAMES_PER_RUN as f64 * FRAME_RATE == AUDIO_SAMPLE_RATE as f64);

#[derive(Clone, Copy, Default)]
struct Callbacks {
    environment: EnvironmentCallback,
    video_refresh: VideoRefreshCallback,
    audio_sample: AudioSampleCallback,
    audio_sample_batch: AudioSampleBatchCallback,
    input_poll: InputPollCallback,
    input_state: InputStateCallback,
}

#[derive(Default)]
struct Core {
    callbacks: Callbacks,
    emulator: Option<MrpMachine>,
    audio: Option<AudioPlayer>,
    /// Raw bytes of the loaded package, kept so `retro_reset` can reload it.
    content: Vec<u8>,
    elapsed: Duration,
    /// Whether the core draws its own keypad below the guest screen.
    virtual_keypad: bool,
    /// Pointer key currently held on the keypad.
    keypad: KeypadHold,
    /// RGB565 frame that hosts the guest screen plus the keypad dock.
    video_frame: Vec<u16>,
    /// Last presented size reported to the frontend, so a live keypad toggle
    /// can notify it of the new geometry.
    presented: (u32, u32),
}

impl Core {
    fn set_emulator(&mut self, mut emulator: MrpMachine) {
        let audio = AudioPlayer::new(AUDIO_SAMPLE_RATE);
        emulator.set_audio_sink(Box::new(audio.clone()));
        self.audio = Some(audio);
        self.emulator = Some(emulator);
        self.elapsed = Duration::ZERO;
        self.presented = (0, 0);
    }
}

/// The libretro ABI may invoke callbacks from different threads, but the
/// frontend serializes them; the machine's `Rc` graph is single-threaded in
/// practice. This wrapper marks the guarded core `Send` — the one unsafe
/// promise at the libretro boundary.
struct SendCore(Core);
unsafe impl Send for SendCore {}
impl std::ops::Deref for SendCore {
    type Target = Core;
    fn deref(&self) -> &Core {
        &self.0
    }
}
impl std::ops::DerefMut for SendCore {
    fn deref_mut(&mut self) -> &mut Core {
        &mut self.0
    }
}

static CORE: Mutex<SendCore> = Mutex::new(SendCore(Core {
    callbacks: Callbacks {
        environment: None,
        video_refresh: None,
        audio_sample: None,
        audio_sample_batch: None,
        input_poll: None,
        input_state: None,
    },
    emulator: None,
    audio: None,
    content: Vec::new(),
    elapsed: Duration::ZERO,
    virtual_keypad: false,
    keypad: KeypadHold::new(),
    video_frame: Vec::new(),
    presented: (0, 0),
}));

fn core() -> MutexGuard<'static, SendCore> {
    CORE.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Run `body`, turning a panic into `fallback`.
///
/// A panic must never unwind across the C ABI: the host would be torn down
/// with us. Swallowing it keeps the session recoverable and leaves a log
/// entry.
fn guard<T>(fallback: T, body: impl FnOnce() -> T) -> T {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(body)) {
        Ok(value) => value,
        Err(payload) => {
            let detail = payload
                .downcast_ref::<&str>()
                .map(|text| (*text).to_owned())
                .or_else(|| payload.downcast_ref::<String>().cloned())
                .unwrap_or_else(|| "unknown panic".to_owned());
            log::error!("MrpEmu libretro entry point panicked: {detail}");
            fallback
        }
    }
}

/// Frontend log sink installed through `RETRO_ENVIRONMENT_GET_LOG_INTERFACE`.
///
/// It lives outside `CORE` so logging while the core mutex is held cannot
/// deadlock. Native builds only: over wasm the callback cannot be called
/// safely (see `LogCallback`) and stderr carries the message instead.
#[cfg(not(target_os = "emscripten"))]
static FRONTEND_LOG: Mutex<LogCallback> = Mutex::new(None);

pub(crate) fn call_environment(
    callback: EnvironmentCallback,
    command: u32,
    data: *mut c_void,
) -> bool {
    callback.is_some_and(|callback| unsafe { callback(command, data) })
}

/// Ask the frontend which way its display is oriented.
///
/// Frontends without this private extension return false, leaving the keypad
/// layout on the guest screen aspect ratio.
fn host_keypad_orientation(environment: EnvironmentCallback) -> KeypadOrientation {
    let mut landscape: u32 = 0;
    if !call_environment(
        environment,
        ENVIRONMENT_GET_HOST_ORIENTATION,
        ptr::from_mut(&mut landscape).cast(),
    ) {
        return KeypadOrientation::Auto;
    }
    if landscape != 0 {
        KeypadOrientation::Landscape
    } else {
        KeypadOrientation::Portrait
    }
}

const ANALOG_DEADZONE: i16 = 0x4000;

const PAD_KEYS: [MrpKey; 19] = [
    MrpKey::Up,
    MrpKey::Down,
    MrpKey::Left,
    MrpKey::Right,
    MrpKey::Ok,
    MrpKey::LeftSoft,
    MrpKey::RightSoft,
    MrpKey::Num0,
    MrpKey::Num1,
    MrpKey::Num2,
    MrpKey::Num3,
    MrpKey::Num4,
    MrpKey::Num5,
    MrpKey::Num6,
    MrpKey::Num7,
    MrpKey::Num8,
    MrpKey::Num9,
    MrpKey::Star,
    MrpKey::Pound,
];

/// RetroPad buttons the core reads, paired with their libretro input
/// descriptors.
///
/// The layout mirrors the standalone gamepad mapper: D-pad and sticks move,
/// Start confirms, A/B are the left/right soft keys, X/Y are `*`/`#`, L3 is
/// the number layer modifier, and L types 0 only while L3 is held. Unused
/// buttons are not registered.
const JOYPAD_MAP: &[(u32, &CStr)] = &[
    (JOYPAD_UP, c"D-Pad Up"),
    (JOYPAD_DOWN, c"D-Pad Down"),
    (JOYPAD_LEFT, c"D-Pad Left"),
    (JOYPAD_RIGHT, c"D-Pad Right"),
    (JOYPAD_START, c"OK / Confirm"),
    (JOYPAD_A, c"Left soft key"),
    (JOYPAD_B, c"Right soft key"),
    (JOYPAD_X, c"Star (*) key"),
    (JOYPAD_Y, c"Hash (#) key"),
    (JOYPAD_L, c"0 (hold L3)"),
    (JOYPAD_L3, c"Number layer modifier (hold)"),
];

/// Maps RetroPad buttons and analog sticks onto all 19 guest key states.
fn retro_pad_key_states(
    is_pressed: impl Fn(u32) -> bool,
    analog: impl Fn(u32, u32) -> i16,
) -> Vec<(MrpKey, bool)> {
    let stick_up = analog(ANALOG_INDEX_LEFT, ANALOG_Y) < -ANALOG_DEADZONE
        || analog(ANALOG_INDEX_RIGHT, ANALOG_Y) < -ANALOG_DEADZONE;
    let stick_down = analog(ANALOG_INDEX_LEFT, ANALOG_Y) > ANALOG_DEADZONE
        || analog(ANALOG_INDEX_RIGHT, ANALOG_Y) > ANALOG_DEADZONE;
    let stick_left = analog(ANALOG_INDEX_LEFT, ANALOG_X) < -ANALOG_DEADZONE
        || analog(ANALOG_INDEX_RIGHT, ANALOG_X) < -ANALOG_DEADZONE;
    let stick_right = analog(ANALOG_INDEX_LEFT, ANALOG_X) > ANALOG_DEADZONE
        || analog(ANALOG_INDEX_RIGHT, ANALOG_X) > ANALOG_DEADZONE;

    let up = is_pressed(JOYPAD_UP) || stick_up;
    let down = is_pressed(JOYPAD_DOWN) || stick_down;
    let left = is_pressed(JOYPAD_LEFT) || stick_left;
    let right = is_pressed(JOYPAD_RIGHT) || stick_right;

    // Number layer: L3 suppresses the normal pad keys while held. Directions
    // are 1-4 (up, down, left, right), face buttons are 5-8 (A, B, X, Y),
    // Start is 9, and L is 0.
    if is_pressed(JOYPAD_L3) {
        return PAD_KEYS
            .iter()
            .map(|&key| {
                let pressed = match key {
                    MrpKey::Num1 => up,
                    MrpKey::Num2 => down,
                    MrpKey::Num3 => left,
                    MrpKey::Num4 => right,
                    MrpKey::Num5 => is_pressed(JOYPAD_A),
                    MrpKey::Num6 => is_pressed(JOYPAD_B),
                    MrpKey::Num7 => is_pressed(JOYPAD_X),
                    MrpKey::Num8 => is_pressed(JOYPAD_Y),
                    MrpKey::Num9 => is_pressed(JOYPAD_START),
                    MrpKey::Num0 => is_pressed(JOYPAD_L),
                    _ => false,
                };
                (key, pressed)
            })
            .collect();
    }

    PAD_KEYS
        .iter()
        .map(|&key| {
            let pressed = match key {
                MrpKey::Up => up,
                MrpKey::Down => down,
                MrpKey::Left => left,
                MrpKey::Right => right,
                MrpKey::Ok => is_pressed(JOYPAD_START),
                MrpKey::LeftSoft => is_pressed(JOYPAD_A),
                MrpKey::RightSoft => is_pressed(JOYPAD_B),
                MrpKey::Star => is_pressed(JOYPAD_X),
                MrpKey::Pound => is_pressed(JOYPAD_Y),
                _ => false,
            };
            (key, pressed)
        })
        .collect()
}

/// Maps polled keyboard keys onto all 19 guest key states.
///
/// Mirrors the standalone frontend's default key map one-to-one: digits
/// 0–9, X/Z for the left/right soft keys, S/A for `*`/`#`, Enter for OK, and
/// the arrow keys. Each guest key has exactly one host key.
fn keyboard_key_states(is_pressed: impl Fn(u32) -> bool) -> Vec<(MrpKey, bool)> {
    PAD_KEYS
        .iter()
        .map(|&key| {
            let pressed = match key {
                MrpKey::Num0 => is_pressed(RETROK_0),
                MrpKey::Num1 => is_pressed(RETROK_1),
                MrpKey::Num2 => is_pressed(RETROK_2),
                MrpKey::Num3 => is_pressed(RETROK_3),
                MrpKey::Num4 => is_pressed(RETROK_4),
                MrpKey::Num5 => is_pressed(RETROK_5),
                MrpKey::Num6 => is_pressed(RETROK_6),
                MrpKey::Num7 => is_pressed(RETROK_7),
                MrpKey::Num8 => is_pressed(RETROK_8),
                MrpKey::Num9 => is_pressed(RETROK_9),
                MrpKey::LeftSoft => is_pressed(RETROK_X),
                MrpKey::RightSoft => is_pressed(RETROK_Z),
                MrpKey::Ok => is_pressed(RETROK_RETURN),
                MrpKey::Up => is_pressed(RETROK_UP),
                MrpKey::Down => is_pressed(RETROK_DOWN),
                MrpKey::Left => is_pressed(RETROK_LEFT),
                MrpKey::Right => is_pressed(RETROK_RIGHT),
                MrpKey::Star => is_pressed(RETROK_S),
                MrpKey::Pound => is_pressed(RETROK_A),
            };
            (key, pressed)
        })
        .collect()
}

/// Combines RetroPad, analog sticks and keyboard as a logical OR per guest
/// key.
fn combined_key_states(
    pad: impl Fn(u32) -> bool,
    analog: impl Fn(u32, u32) -> i16,
    keyboard: impl Fn(u32) -> bool,
) -> Vec<(MrpKey, bool)> {
    let mut states = retro_pad_key_states(&pad, analog);
    for (key, pressed) in keyboard_key_states(keyboard) {
        if let Some((_, pad_pressed)) = states.iter_mut().find(|(pad_key, _)| *pad_key == key) {
            *pad_pressed |= pressed;
        }
    }
    states
}

/// Builds the libretro input descriptor array with its NULL terminator.
fn input_descriptors() -> Vec<InputDescriptor> {
    let mut descriptors: Vec<InputDescriptor> = JOYPAD_MAP
        .iter()
        .map(|(id, description)| InputDescriptor {
            port: 0,
            device: DEVICE_JOYPAD,
            index: 0,
            id: *id,
            description: description.as_ptr(),
        })
        .collect();
    descriptors.push(InputDescriptor {
        port: 0,
        device: DEVICE_POINTER,
        index: 0,
        id: POINTER_PRESSED,
        description: c"Touch / Virtual Keypad".as_ptr(),
    });
    descriptors.push(InputDescriptor {
        port: 0,
        device: DEVICE_NONE,
        index: 0,
        id: 0,
        description: ptr::null(),
    });
    descriptors
}

struct FrontendLogger;

impl log::Log for FrontendLogger {
    fn enabled(&self, _metadata: &log::Metadata) -> bool {
        true
    }

    fn log(&self, record: &log::Record) {
        if !self.enabled(record.metadata()) {
            return;
        }
        let level = match record.level() {
            log::Level::Error => LOG_ERROR,
            log::Level::Warn => LOG_WARN,
            log::Level::Info => LOG_INFO,
            log::Level::Debug | log::Level::Trace => LOG_DEBUG,
        };

        // EmulatorJS forwards stderr to the browser console.
        #[cfg(target_os = "emscripten")]
        {
            let _ = level;
            eprintln!("{}", record.args());
        }

        // The message itself is the format string, so percent signs in content
        // paths have to be escaped before reaching the frontend's printf.
        #[cfg(not(target_os = "emscripten"))]
        {
            let line = format!("{}\n", record.args()).replace('%', "%%");
            let Ok(message) = CString::new(line) else {
                return;
            };
            let callback = *FRONTEND_LOG
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if let Some(callback) = callback {
                unsafe { callback(level, message.as_ptr()) };
            }
        }
    }

    fn flush(&self) {}
}

static LOGGER: FrontendLogger = FrontendLogger;

#[no_mangle]
pub extern "C" fn retro_set_environment(callback: EnvironmentCallback) {
    guard((), || {
        core().callbacks.environment = callback;
        // Queried natively only; over wasm the interface is unusable, so
        // logging falls back to stderr.
        #[cfg(not(target_os = "emscripten"))]
        {
            let mut log = LogCallbackStruct { log: None };
            if call_environment(
                callback,
                ENVIRONMENT_GET_LOG_INTERFACE,
                ptr::from_mut(&mut log).cast(),
            ) {
                *FRONTEND_LOG
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner()) = log.log;
            }
        }

        let mut support_no_game = false;
        call_environment(
            callback,
            ENVIRONMENT_SET_SUPPORT_NO_GAME,
            ptr::from_mut(&mut support_no_game).cast(),
        );
    });
}

#[no_mangle]
pub extern "C" fn retro_set_video_refresh(callback: VideoRefreshCallback) {
    guard((), || core().callbacks.video_refresh = callback);
}

#[no_mangle]
pub extern "C" fn retro_set_audio_sample(callback: AudioSampleCallback) {
    guard((), || core().callbacks.audio_sample = callback);
}

#[no_mangle]
pub extern "C" fn retro_set_audio_sample_batch(callback: AudioSampleBatchCallback) {
    guard((), || core().callbacks.audio_sample_batch = callback);
}

#[no_mangle]
pub extern "C" fn retro_set_input_poll(callback: InputPollCallback) {
    guard((), || core().callbacks.input_poll = callback);
}

#[no_mangle]
pub extern "C" fn retro_set_input_state(callback: InputStateCallback) {
    guard((), || core().callbacks.input_state = callback);
}

#[no_mangle]
pub extern "C" fn retro_init() {
    guard((), || {
        let _ = log::set_logger(&LOGGER);
        log::set_max_level(log::LevelFilter::Debug);
    });
}

#[no_mangle]
pub extern "C" fn retro_deinit() {
    guard((), || {
        let mut core = core();
        core.emulator = None;
        core.audio = None;
        core.content.clear();
    });
}

#[no_mangle]
pub extern "C" fn retro_api_version() -> u32 {
    guard(API_VERSION, || API_VERSION)
}

#[no_mangle]
/// # Safety
/// `info` must be null or point to writable `SystemInfo` storage.
pub unsafe extern "C" fn retro_get_system_info(info: *mut SystemInfo) {
    guard((), || {
        let Some(info) = (unsafe { info.as_mut() }) else {
            return;
        };
        *info = SystemInfo {
            library_name: c"MrpEmu".as_ptr(),
            library_version: concat!(env!("CARGO_PKG_VERSION"), "\0").as_ptr().cast(),
            valid_extensions: c"mrp".as_ptr(),
            need_fullpath: true,
            block_extract: false,
        };
    });
}

#[no_mangle]
/// # Safety
/// `info` must be null or point to writable `SystemAvInfo` storage.
pub unsafe extern "C" fn retro_get_system_av_info(info: *mut SystemAvInfo) {
    guard((), || {
        let Some(info) = (unsafe { info.as_mut() }) else {
            return;
        };
        let core = core();
        let (width, height) = core
            .emulator
            .as_ref()
            .map(|emulator| (emulator.screen().width(), emulator.screen().height()))
            .unwrap_or((
                mrpemu_core::display::DEFAULT_WIDTH,
                mrpemu_core::display::DEFAULT_HEIGHT,
            ));
        let (presented_width, presented_height) = presented_size(
            width,
            height,
            core.virtual_keypad,
            host_keypad_orientation(core.callbacks.environment),
        );
        *info = SystemAvInfo {
            geometry: GameGeometry {
                base_width: presented_width,
                base_height: presented_height,
                max_width: presented_width,
                max_height: presented_height,
                aspect_ratio: presented_width as f32 / presented_height as f32,
            },
            timing: SystemTiming {
                fps: FRAME_RATE,
                sample_rate: f64::from(AUDIO_SAMPLE_RATE),
            },
        };
    });
}

/// The presented size the core emits: guest size, or the guest plus the
/// keypad dock (portrait) / side rails (landscape).
fn presented_size(
    width: u16,
    height: u16,
    virtual_keypad: bool,
    orientation: KeypadOrientation,
) -> (u32, u32) {
    let width = u32::from(width);
    let height = u32::from(height);
    if !virtual_keypad {
        return (width, height);
    }
    Layout::with_orientation(width, height, orientation).canvas_size()
}

/// Report a changed presented size (from a live keypad toggle) so the
/// frontend resizes the viewport instead of stretching the previous one.
fn notify_display_geometry(environment: EnvironmentCallback, width: u32, height: u32) {
    let geometry = GameGeometry {
        base_width: width,
        base_height: height,
        max_width: width,
        max_height: height,
        aspect_ratio: width as f32 / height as f32,
    };
    if call_environment(
        environment,
        ENVIRONMENT_SET_GEOMETRY,
        &geometry as *const _ as *mut c_void,
    ) {
        log::info!("Frontend accepted display geometry {width}x{height}");
    } else {
        log::warn!("Frontend did not accept display geometry {width}x{height}");
    }
}

#[no_mangle]
pub extern "C" fn retro_set_controller_port_device(_port: u32, _device: u32) {
    // The core polls both the joypad and pointer on port 0.
}

#[no_mangle]
pub extern "C" fn retro_reset() {
    guard((), || {
        let mut core = core();
        let environment = core.callbacks.environment;
        let applied = options::read_core_options(environment);
        let Some(emulator) = core.emulator.as_ref() else {
            return;
        };
        let files = emulator.vfs().clone();
        match MrpMachine::load(core.content.clone()) {
            Ok(mut emulator) => {
                // `load` resolves the database entry (or the 240x320
                // default); an explicit option overrides it.
                if let Some((width, height)) = applied.resolution {
                    emulator.set_resolution(width, height);
                }
                *emulator.vfs_mut() = files;
                core.virtual_keypad = applied.virtual_keypad;
                core.keypad.clear();
                core.set_emulator(emulator);
                if let Some(emulator) = core.emulator.as_mut() {
                    emulator.set_volume(applied.volume);
                }
            }
            Err(error) => log::error!("reset failed: {error}"),
        }
    });
}

#[no_mangle]
pub extern "C" fn retro_run() {
    guard((), || {
        let mut core = core();
        // Snapshot the callback set (all function pointers) before taking the
        // emulator, so the rest of the frame can use both freely.
        let callbacks = core.0.callbacks;
        let Some(mut emulator) = core.0.emulator.take() else {
            return;
        };

        if let Some(poll) = callbacks.input_poll {
            unsafe { poll() };
        }

        let environment = callbacks.environment;
        if options::core_options_changed(environment) {
            let applied = options::read_core_options(environment);
            emulator.set_volume(applied.volume);
            let target = applied.resolution.unwrap_or_else(|| {
                mrpemu_core::resolution_db::resolution_for_package(emulator.package())
                    .unwrap_or(mrpemu_core::resolution_db::DEFAULT_RESOLUTION)
            });
            if (u32::from(target.0), u32::from(target.1))
                != (
                    emulator.screen().width().into(),
                    emulator.screen().height().into(),
                )
            {
                log::info!(
                    "resolution change to {}x{} takes effect after reset",
                    target.0,
                    target.1
                );
            }
            core.0.virtual_keypad = applied.virtual_keypad;
            if !core.0.virtual_keypad {
                core.0.keypad.clear();
            }
            log::info!(
                "core options applied: volume={} virtual_keypad={}",
                applied.volume,
                applied.virtual_keypad
            );
        }

        let virtual_keypad = core.0.virtual_keypad;
        let orientation = host_keypad_orientation(environment);
        update_input(
            &mut emulator,
            virtual_keypad,
            orientation,
            &mut core.0.keypad,
            |device, index, id| {
                callbacks
                    .input_state
                    .map_or(0, |callback| unsafe { callback(0, device, index, id) })
            },
        );

        emulator.run_frame_at(core.0.elapsed);
        core.0.elapsed += Duration::from_secs_f64(1.0 / FRAME_RATE);

        let screen = emulator.screen();
        let width = u32::from(screen.width());
        let height = u32::from(screen.height());
        let (presented_width, presented_height) =
            presented_size(screen.width(), screen.height(), virtual_keypad, orientation);
        if core.0.presented != (presented_width, presented_height) {
            core.0.presented = (presented_width, presented_height);
            notify_display_geometry(environment, presented_width, presented_height);
        }
        if let Some(video_refresh) = callbacks.video_refresh {
            if virtual_keypad {
                // Host the guest screen inside the keypad canvas: the dock sits
                // below in portrait, the side rails flank the centred guest in
                // landscape.
                core.0
                    .video_frame
                    .resize((presented_width * presented_height) as usize, 0);
                let layout = Layout::with_orientation(width, height, orientation);
                let guest_x = layout.guest_x() as usize;
                let guest_y = layout.guest_y() as usize;
                let stride = presented_width as usize;
                for row in 0..height as usize {
                    let src = row * width as usize;
                    let dst = (row + guest_y) * stride + guest_x;
                    core.0.video_frame[dst..dst + width as usize]
                        .copy_from_slice(&screen.pixels()[src..src + width as usize]);
                }
                let held = core.0.keypad.held();
                virtual_keypad::draw_with_orientation(
                    &mut core.0.video_frame,
                    presented_width,
                    presented_height,
                    width,
                    height,
                    orientation,
                    held,
                );
                unsafe {
                    video_refresh(
                        core.0.video_frame.as_ptr().cast(),
                        presented_width,
                        presented_height,
                        (presented_width * 2) as usize,
                    );
                }
            } else {
                unsafe {
                    video_refresh(
                        screen.pixels().as_ptr().cast(),
                        width,
                        height,
                        (width * 2) as usize,
                    );
                }
            }
        }

        let audio = core.0.audio.clone();
        let batch = callbacks.audio_sample_batch;
        let sample = callbacks.audio_sample;
        core.0.emulator = Some(emulator);
        drop(core);

        if let Some(audio) = audio {
            submit_audio(&audio, batch, sample);
        }
    });
}

fn update_input(
    emulator: &mut MrpMachine,
    virtual_keypad: bool,
    orientation: KeypadOrientation,
    keypad: &mut KeypadHold,
    read: impl Fn(u32, u32, u32) -> i16,
) {
    let pad = |id| read(DEVICE_JOYPAD, 0, id) != 0;
    let analog = |index, id| read(DEVICE_ANALOG, index, id);
    let keyboard = |id| read(DEVICE_KEYBOARD, 0, id) != 0;
    let states = combined_key_states(pad, analog, keyboard);
    update_pointer(emulator, virtual_keypad, orientation, keypad, |id| {
        read(DEVICE_POINTER, 0, id)
    });

    let keypad_key = keypad.held();
    for (key, state_pressed) in states {
        if state_pressed || keypad_key == Some(key) {
            emulator.input_mut().press(key);
        } else {
            emulator.input_mut().release(key);
        }
    }
}

/// Applies pointer touches and the optional on-screen keypad dock.
fn update_pointer(
    emulator: &mut MrpMachine,
    virtual_keypad: bool,
    orientation: KeypadOrientation,
    keypad: &mut KeypadHold,
    read: impl Fn(u32) -> i16,
) {
    let x = read(POINTER_X);
    let y = read(POINTER_Y);
    let pressed = read(POINTER_PRESSED) != 0;
    if x == i16::MIN || y == i16::MIN {
        // No pointer event this frame: drop any keypad hold and lift touch.
        keypad.clear();
        emulator.input_mut().release_touch();
        return;
    }

    let screen = emulator.screen();
    let width = screen.width();
    let height = screen.height();
    if virtual_keypad {
        // The pointer maps to the presented frame: the guest screen plus the
        // keypad area. Normalise against the full canvas, then decide whether
        // it lands on the keypad or the guest screen.
        let (canvas_width, canvas_height) = presented_size(width, height, true, orientation);
        let canvas_x = pointer_to_pixel(x, canvas_width as u16);
        let canvas_y = pointer_to_pixel(y, canvas_height as u16);
        let layout = Layout::with_orientation(u32::from(width), u32::from(height), orientation);
        if layout.in_keypad_area(i32::from(canvas_x), i32::from(canvas_y)) {
            let key = layout
                .button_at(i32::from(canvas_x), i32::from(canvas_y))
                .map(|button| button.key);
            keypad.set(if pressed { key } else { None });
            // Clicks in the keypad area, including gaps, never leak as guest
            // touches.
            emulator.input_mut().release_touch();
            return;
        }
        keypad.clear();
        let px = canvas_x
            .saturating_sub(layout.guest_x() as u16)
            .min(width - 1);
        let py = canvas_y
            .saturating_sub(layout.guest_y() as u16)
            .min(height - 1);
        if pressed {
            emulator.input_mut().set_touch(px, py, true);
        } else {
            emulator.input_mut().release_touch();
        }
        return;
    }

    let px = pointer_to_pixel(x, width);
    let py = pointer_to_pixel(y, height);
    if pressed {
        emulator.input_mut().set_touch(px, py, true);
    } else {
        // A touchscreen may stop reporting position as soon as the finger lifts.
        emulator.input_mut().release_touch();
    }
}

fn pointer_to_pixel(position: i16, size: u16) -> u16 {
    // Libretro normalizes the video viewport to -32767..=32767 on both axes.
    let half_range = i64::from(i16::MAX);
    let offset = i64::from(position) + half_range;
    let last_pixel = i64::from(size.saturating_sub(1));
    ((offset * last_pixel + half_range) / (2 * half_range)) as u16
}

fn submit_audio(audio: &AudioPlayer, batch: AudioSampleBatchCallback, sample: AudioSampleCallback) {
    let mut stereo = [[0.0; 2]; AUDIO_FRAMES_PER_RUN];
    audio.render(&mut stereo);
    let pcm = stereo.map(|frame| frame.map(|value| (value * 32768.0) as i16));
    if let Some(batch) = batch {
        unsafe { batch(pcm.as_flattened().as_ptr(), pcm.len()) };
    } else if let Some(sample) = sample {
        for [left, right] in pcm {
            unsafe { sample(left, right) };
        }
    }
}

#[no_mangle]
/// # Safety
/// `info` must be null or point to readable `GameInfo` storage whose `path`
/// outlives the call.
pub unsafe extern "C" fn retro_load_game(info: *const GameInfo) -> bool {
    guard(false, || {
        let Some(info) = (unsafe { info.as_ref() }) else {
            return false;
        };
        if info.path.is_null() {
            log::error!("content must be provided as a full path");
            return false;
        }
        let path = PathBuf::from(
            unsafe { CStr::from_ptr(info.path) }
                .to_string_lossy()
                .as_ref(),
        );

        let mut emulator = match MrpMachine::from_path(&path) {
            Ok(emulator) => emulator,
            Err(error) => {
                log::error!("failed to load {}: {error}", path.display());
                return false;
            }
        };

        let environment = core().callbacks.environment;
        let mut system_dir: *const c_char = ptr::null();
        let directory = if call_environment(
            environment,
            ENVIRONMENT_GET_SYSTEM_DIRECTORY,
            ptr::from_mut(&mut system_dir).cast(),
        ) && !system_dir.is_null()
        {
            Some(PathBuf::from(
                unsafe { CStr::from_ptr(system_dir) }
                    .to_string_lossy()
                    .as_ref(),
            ))
        } else {
            None
        };
        for &name in mrpemu_core::vfs::DEVICE_FILES {
            if let Some(data) = directory
                .as_deref()
                .into_iter()
                .chain(path.parent())
                .find_map(|root| std::fs::read(root.join(name)).ok())
            {
                emulator.vfs_mut().write(name, data);
            }
        }

        // Per-game persistence directory: guest-created files (save data,
        // configs) live here and reload with the content on the next run.
        let environment = core().callbacks.environment;
        let mut save_dir: *const c_char = ptr::null();
        if call_environment(
            environment,
            ENVIRONMENT_GET_SAVE_DIRECTORY,
            ptr::from_mut(&mut save_dir).cast(),
        ) && !save_dir.is_null()
        {
            let save_directory = PathBuf::from(
                unsafe { CStr::from_ptr(save_dir) }
                    .to_string_lossy()
                    .as_ref(),
            );
            emulator.set_persist_dir(save_directory);
        }

        let mut core = core();
        let mut pixel_format = PIXEL_FORMAT_RGB565;
        if !call_environment(
            core.callbacks.environment,
            ENVIRONMENT_SET_PIXEL_FORMAT,
            ptr::from_mut(&mut pixel_format).cast(),
        ) {
            log::error!("the frontend did not accept RGB565 video");
            return false;
        }
        let descriptors = input_descriptors();
        call_environment(
            core.callbacks.environment,
            ENVIRONMENT_SET_INPUT_DESCRIPTORS,
            descriptors.as_ptr().cast_mut().cast(),
        );

        let environment = core.callbacks.environment;
        if options::set_core_options(environment) {
            let applied = options::read_core_options(environment);
            log::info!("core options applied: volume={}", applied.volume);
        }

        log::info!(
            "loaded {:?} (internal name {:?}, app id {}) from {}",
            emulator.header().display_name,
            emulator.header().internal_name,
            emulator.header().app_id,
            path.display()
        );
        core.content = emulator.package().to_vec();
        let environment = core.callbacks.environment;
        let applied = options::read_core_options(environment);
        // Explicit option wins over the package's resolution-database entry
        // (which `MrpMachine::from_path` already applied).
        if let Some((width, height)) = applied.resolution {
            emulator.set_resolution(width, height);
        }
        log::info!(
            "screen: {}x{}",
            emulator.screen().width(),
            emulator.screen().height()
        );
        core.virtual_keypad = applied.virtual_keypad;
        core.keypad.clear();
        core.set_emulator(emulator);
        if let Some(emulator) = core.emulator.as_mut() {
            emulator.set_volume(applied.volume);
        }
        true
    })
}

#[no_mangle]
pub extern "C" fn retro_unload_game() {
    guard((), || {
        let mut core = core();
        if let Some(emulator) = core.emulator.as_mut() {
            if let Err(error) = emulator.flush_persistence() {
                log::warn!("persistence flush failed: {error}");
            }
        }
        core.emulator = None;
        core.audio = None;
        core.content.clear();
    });
}

#[no_mangle]
pub extern "C" fn retro_get_region() -> u32 {
    guard(REGION_NTSC, || REGION_NTSC)
}

#[no_mangle]
pub extern "C" fn retro_load_game_special(
    _game_type: u32,
    _info: *const GameInfo,
    _num_info: usize,
) -> bool {
    guard(false, || false)
}

#[no_mangle]
pub extern "C" fn retro_serialize_size() -> usize {
    // The machine snapshot travels in a fixed-capacity buffer so the
    // frontend can allocate once; guest memory dominates the payload.
    guard(0, || save_state::SERIALIZED_SIZE)
}

#[no_mangle]
/// # Safety
/// `data` must be null or point to writable storage of at least `size` bytes.
pub unsafe extern "C" fn retro_serialize(data: *mut c_void, size: usize) -> bool {
    guard(false, || {
        let mut core = core();
        let Some(emulator) = core.emulator.as_mut() else {
            return false;
        };
        if size < save_state::SERIALIZED_SIZE || data.is_null() {
            log::error!("save-state buffer too small: {size}");
            return false;
        }
        let buffer = unsafe { std::slice::from_raw_parts_mut(data.cast::<u8>(), size) };
        match save_state::encode_machine(emulator, buffer) {
            Ok(()) => {
                // Persisted guest files ride along with every state save so
                // the on-disk save data stays current.
                if let Some(error) = emulator.flush_persistence().err() {
                    log::warn!("persistence flush failed: {error}");
                }
                true
            }
            Err(error) => {
                log::error!("failed to encode save state: {error}");
                false
            }
        }
    })
}

#[no_mangle]
/// # Safety
/// `data` must be null or point to readable storage of at least `size` bytes.
pub unsafe extern "C" fn retro_unserialize(data: *const c_void, size: usize) -> bool {
    guard(false, || {
        let audio = core().audio.clone();
        let mut core = core();
        let Some(emulator) = core.emulator.as_mut() else {
            return false;
        };
        if data.is_null() || size == 0 {
            return false;
        }
        let buffer = unsafe { std::slice::from_raw_parts(data.cast::<u8>(), size) };
        let crc = save_state::content_crc32(emulator);
        let mut restored = match save_state::decode_machine(buffer, crc) {
            Ok(restored) => restored,
            Err(error) => {
                log::error!("failed to restore save state: {error}");
                return false;
            }
        };
        // The snapshot parks the discarding sink; reconnect the live player.
        if let Some(audio) = audio {
            restored.set_audio_sink(Box::new(audio));
        }
        *emulator = restored;
        log::info!("save state restored");
        true
    })
}

#[no_mangle]
pub extern "C" fn retro_cheat_reset() {}

#[no_mangle]
pub extern "C" fn retro_cheat_set(_index: u32, _enabled: bool, _code: *const c_char) {}

#[no_mangle]
/// # Safety
/// `id` must be a valid `RETRO_MEMORY_*` index.
pub unsafe extern "C" fn retro_get_memory_data(_id: u32) -> *mut c_void {
    guard(ptr::null_mut(), ptr::null_mut)
}

#[no_mangle]
pub extern "C" fn retro_get_memory_size(_id: u32) -> usize {
    guard(0, || 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use mrpemu_core::audio::{AudioSink, PcmClip};
    use mrpemu_core::format::{FULL_HEADER_SIZE, MRP_MAGIC};
    use mrpemu_core::input::InputState;

    static CAPTURE: Mutex<Vec<[i16; 2]>> = Mutex::new(Vec::new());

    unsafe extern "C" fn capture_batch(data: *const i16, frames: usize) -> usize {
        let samples = unsafe { std::slice::from_raw_parts(data, frames * 2) };
        CAPTURE
            .lock()
            .unwrap()
            .extend_from_slice(samples.as_chunks::<2>().0);
        frames
    }

    unsafe extern "C" fn capture_sample(left: i16, right: i16) {
        CAPTURE.lock().unwrap().push([left, right]);
    }

    fn sample_content() -> Vec<u8> {
        let mut content = vec![0; FULL_HEADER_SIZE];
        content[..4].copy_from_slice(&MRP_MAGIC);
        for offset in [4, 8, 12] {
            content[offset..offset + 4].copy_from_slice(&200u32.to_le_bytes());
        }
        content
    }

    #[test]
    fn maps_pointer_and_releases_at_the_last_position_alongside_joypad() {
        let mut emulator = MrpMachine::load(sample_content()).unwrap();
        emulator.set_resolution(320, 480);
        let mut keypad = KeypadHold::new();

        for ((x, y, pressed), (pixel_x, pixel_y, touch_active)) in [
            ((-32767, 32767, 1), (0, 479, true)),
            ((-16384, -16384, 1), (80, 120, true)),
            ((0, -32767, 1), (160, 0, true)),
            ((0, 0, 0), (160, 0, false)),
            ((32767, 0, 1), (319, 240, true)),
            ((i16::MIN, 0, 1), (319, 240, false)),
        ] {
            update_input(
                &mut emulator,
                false,
                KeypadOrientation::Auto,
                &mut keypad,
                |device, _index, id| match (device, id) {
                    (DEVICE_JOYPAD, JOYPAD_START) => 1,
                    (DEVICE_POINTER, POINTER_X) => x,
                    (DEVICE_POINTER, POINTER_Y) => y,
                    (DEVICE_POINTER, POINTER_PRESSED) => pressed,
                    _ => 0,
                },
            );
            let mut expected = InputState::new();
            expected.press(MrpKey::Ok);
            expected.set_touch(pixel_x, pixel_y, touch_active);
            assert_eq!(emulator.input(), &expected);
        }
    }

    #[test]
    fn keypad_pointer_hits_the_key_and_suppresses_touch() {
        let mut emulator = MrpMachine::load(sample_content()).unwrap();
        emulator.set_resolution(240, 320);
        let mut keypad = KeypadHold::new();

        // The down key sits on row 3 of the dock. Press exactly at its centre:
        // the guest must receive the Down key, not a touch, and the dock tap
        // must not leak through.
        let layout = Layout::new(240, 320);
        let down = layout.button_rect(2, 1).unwrap();
        let center_x = down.x + down.width / 2;
        let center_y = down.y + down.height / 2;
        let (_, canvas_height) = presented_size(240, 320, true, KeypadOrientation::Auto);
        let pointer_x =
            ((center_x as i64) * 2 * i64::from(i16::MAX) / 240 - i64::from(i16::MAX)) as i16;
        let pointer_y = ((center_y as i64) * 2 * i64::from(i16::MAX) / canvas_height as i64
            - i64::from(i16::MAX)) as i16;

        update_input(
            &mut emulator,
            true,
            KeypadOrientation::Auto,
            &mut keypad,
            |device, _index, id| match (device, id) {
                (DEVICE_POINTER, POINTER_X) => pointer_x,
                (DEVICE_POINTER, POINTER_Y) => pointer_y,
                (DEVICE_POINTER, POINTER_PRESSED) => 1,
                _ => 0,
            },
        );
        assert_eq!(keypad.held(), Some(MrpKey::Down));
        let mut expected = InputState::new();
        expected.press(MrpKey::Down);
        assert_eq!(emulator.input(), &expected);

        // Lifting the pointer clears the hold and releases the key.
        update_input(
            &mut emulator,
            true,
            KeypadOrientation::Auto,
            &mut keypad,
            |device, _index, id| match (device, id) {
                (DEVICE_POINTER, POINTER_X) => pointer_x,
                (DEVICE_POINTER, POINTER_Y) => pointer_y,
                (DEVICE_POINTER, POINTER_PRESSED) => 0,
                _ => 0,
            },
        );
        assert_eq!(keypad.held(), None);
        assert_eq!(emulator.input(), &InputState::new());
    }

    fn pad_states(is_pressed: impl Fn(u32) -> bool) -> Vec<(MrpKey, bool)> {
        retro_pad_key_states(is_pressed, |_, _| 0)
    }

    fn pressed_keys(states: &[(MrpKey, bool)]) -> Vec<MrpKey> {
        states
            .iter()
            .filter(|(_, pressed)| *pressed)
            .map(|(key, _)| *key)
            .collect()
    }

    /// The single button or L3 chord that produces each guest key on RetroPad.
    const PAD_ROUTES: &[(MrpKey, &[u32])] = &[
        (MrpKey::Up, &[JOYPAD_UP]),
        (MrpKey::Down, &[JOYPAD_DOWN]),
        (MrpKey::Left, &[JOYPAD_LEFT]),
        (MrpKey::Right, &[JOYPAD_RIGHT]),
        (MrpKey::Ok, &[JOYPAD_START]),
        (MrpKey::LeftSoft, &[JOYPAD_A]),
        (MrpKey::RightSoft, &[JOYPAD_B]),
        (MrpKey::Star, &[JOYPAD_X]),
        (MrpKey::Pound, &[JOYPAD_Y]),
        (MrpKey::Num1, &[JOYPAD_L3, JOYPAD_UP]),
        (MrpKey::Num2, &[JOYPAD_L3, JOYPAD_DOWN]),
        (MrpKey::Num3, &[JOYPAD_L3, JOYPAD_LEFT]),
        (MrpKey::Num4, &[JOYPAD_L3, JOYPAD_RIGHT]),
        (MrpKey::Num5, &[JOYPAD_L3, JOYPAD_A]),
        (MrpKey::Num6, &[JOYPAD_L3, JOYPAD_B]),
        (MrpKey::Num7, &[JOYPAD_L3, JOYPAD_X]),
        (MrpKey::Num8, &[JOYPAD_L3, JOYPAD_Y]),
        (MrpKey::Num9, &[JOYPAD_L3, JOYPAD_START]),
        (MrpKey::Num0, &[JOYPAD_L3, JOYPAD_L]),
    ];

    #[test]
    fn joypad_uses_unified_retropad_layout() {
        for (id, guest) in [
            (JOYPAD_UP, MrpKey::Up),
            (JOYPAD_DOWN, MrpKey::Down),
            (JOYPAD_LEFT, MrpKey::Left),
            (JOYPAD_RIGHT, MrpKey::Right),
            (JOYPAD_START, MrpKey::Ok),
            (JOYPAD_A, MrpKey::LeftSoft),
            (JOYPAD_B, MrpKey::RightSoft),
            (JOYPAD_X, MrpKey::Star),
            (JOYPAD_Y, MrpKey::Pound),
        ] {
            assert_eq!(
                pressed_keys(&pad_states(|pressed_id| pressed_id == id)),
                [guest],
                "button {id} should map to {guest:?}"
            );
        }
    }

    #[test]
    fn joypad_maps_every_guest_key_from_exactly_one_button_or_chord() {
        assert_eq!(PAD_ROUTES.len(), PAD_KEYS.len());
        let mut seen_keys = Vec::new();
        let mut seen_combos: Vec<&[u32]> = Vec::new();
        for &(guest, combo) in PAD_ROUTES {
            assert!(
                !seen_keys.contains(&guest),
                "{guest:?} is mapped more than once"
            );
            assert!(
                !seen_combos.contains(&combo),
                "{combo:?} is mapped more than once"
            );
            seen_keys.push(guest);
            seen_combos.push(combo);
            assert_eq!(
                pressed_keys(&pad_states(|id| combo.contains(&id))),
                [guest],
                "RetroPad {combo:?} should map to {guest:?}"
            );
        }
        for key in PAD_KEYS {
            assert!(
                seen_keys.contains(&key),
                "{key:?} not reachable from RetroPad"
            );
        }
    }

    #[test]
    fn unused_joypad_buttons_produce_no_guest_key() {
        for id in [JOYPAD_R, JOYPAD_SELECT, JOYPAD_L2, JOYPAD_R2, JOYPAD_R3] {
            assert!(
                pressed_keys(&pad_states(|pressed| pressed == id)).is_empty(),
                "button {id} should be unused"
            );
            assert!(
                pressed_keys(&pad_states(|pressed| pressed == JOYPAD_L3 || pressed == id))
                    .is_empty(),
                "L3 + button {id} should be unused"
            );
        }
        assert!(pressed_keys(&pad_states(|id| id == JOYPAD_L)).is_empty());
        assert!(pressed_keys(&pad_states(|id| id == JOYPAD_L3)).is_empty());
    }

    #[test]
    fn joypad_analog_sticks_move_and_use_libretro_y_axis() {
        let states = retro_pad_key_states(
            |_| false,
            |index, id| {
                if index == ANALOG_INDEX_LEFT && id == ANALOG_Y {
                    -0x5000
                } else if index == ANALOG_INDEX_RIGHT && id == ANALOG_X {
                    0x5000
                } else {
                    0
                }
            },
        );
        assert_eq!(pressed_keys(&states), [MrpKey::Up, MrpKey::Right]);
    }

    #[test]
    fn joypad_number_layer_maps_digits_and_suppresses_normal_keys() {
        let layer = |id: u32| id == JOYPAD_L3;
        for (id, digit) in [
            (JOYPAD_UP, MrpKey::Num1),
            (JOYPAD_DOWN, MrpKey::Num2),
            (JOYPAD_LEFT, MrpKey::Num3),
            (JOYPAD_RIGHT, MrpKey::Num4),
            (JOYPAD_A, MrpKey::Num5),
            (JOYPAD_B, MrpKey::Num6),
            (JOYPAD_X, MrpKey::Num7),
            (JOYPAD_Y, MrpKey::Num8),
            (JOYPAD_START, MrpKey::Num9),
            (JOYPAD_L, MrpKey::Num0),
        ] {
            assert_eq!(
                pressed_keys(&pad_states(
                    |pressed_id| layer(pressed_id) || pressed_id == id
                )),
                [digit],
                "L3 + button {id} should map to {digit:?}"
            );
        }
        assert!(pressed_keys(&pad_states(layer)).is_empty());
        assert_eq!(
            pressed_keys(&pad_states(|id| layer(id) || id == JOYPAD_X)),
            [MrpKey::Num7]
        );
        assert_eq!(
            pressed_keys(&pad_states(|id| layer(id) || id == JOYPAD_A)),
            [MrpKey::Num5]
        );
    }

    fn keyboard_only(is_pressed: impl Fn(u32) -> bool) -> Vec<(MrpKey, bool)> {
        keyboard_key_states(is_pressed)
    }

    #[test]
    fn keyboard_mapping_matches_the_standalone_layout() {
        for (keysym, guest) in [
            (RETROK_X, MrpKey::LeftSoft),
            (RETROK_Z, MrpKey::RightSoft),
            (RETROK_S, MrpKey::Star),
            (RETROK_A, MrpKey::Pound),
            (RETROK_RETURN, MrpKey::Ok),
            (RETROK_UP, MrpKey::Up),
            (RETROK_DOWN, MrpKey::Down),
            (RETROK_LEFT, MrpKey::Left),
            (RETROK_RIGHT, MrpKey::Right),
        ] {
            assert_eq!(
                pressed_keys(&keyboard_only(|key| key == keysym)),
                [guest],
                "keysym {keysym} should map to {guest:?}"
            );
        }
        for digit in 0..=9u32 {
            let guest = match digit {
                0 => MrpKey::Num0,
                1 => MrpKey::Num1,
                2 => MrpKey::Num2,
                3 => MrpKey::Num3,
                4 => MrpKey::Num4,
                5 => MrpKey::Num5,
                6 => MrpKey::Num6,
                7 => MrpKey::Num7,
                8 => MrpKey::Num8,
                _ => MrpKey::Num9,
            };
            assert_eq!(
                pressed_keys(&keyboard_only(|key| key == RETROK_0 + digit)),
                [guest]
            );
        }
    }

    #[test]
    fn keyboard_assigns_each_guest_key_exactly_one_keysym() {
        const KEYBOARD_ROUTES: &[(MrpKey, u32)] = &[
            (MrpKey::Up, RETROK_UP),
            (MrpKey::Down, RETROK_DOWN),
            (MrpKey::Left, RETROK_LEFT),
            (MrpKey::Right, RETROK_RIGHT),
            (MrpKey::Ok, RETROK_RETURN),
            (MrpKey::LeftSoft, RETROK_X),
            (MrpKey::RightSoft, RETROK_Z),
            (MrpKey::Star, RETROK_S),
            (MrpKey::Pound, RETROK_A),
            (MrpKey::Num0, RETROK_0),
            (MrpKey::Num1, RETROK_1),
            (MrpKey::Num2, RETROK_2),
            (MrpKey::Num3, RETROK_3),
            (MrpKey::Num4, RETROK_4),
            (MrpKey::Num5, RETROK_5),
            (MrpKey::Num6, RETROK_6),
            (MrpKey::Num7, RETROK_7),
            (MrpKey::Num8, RETROK_8),
            (MrpKey::Num9, RETROK_9),
        ];
        assert_eq!(KEYBOARD_ROUTES.len(), PAD_KEYS.len());
        let mut seen_keys = Vec::new();
        let mut seen_keysyms = Vec::new();
        for &(guest, keysym) in KEYBOARD_ROUTES {
            assert!(
                !seen_keys.contains(&guest),
                "{guest:?} is mapped more than once"
            );
            assert!(
                !seen_keysyms.contains(&keysym),
                "keysym {keysym} is mapped more than once"
            );
            seen_keys.push(guest);
            seen_keysyms.push(keysym);
            assert_eq!(
                pressed_keys(&keyboard_only(|key| key == keysym)),
                [guest],
                "keysym {keysym} should map to {guest:?}"
            );
        }
        for key in PAD_KEYS {
            assert!(
                seen_keys.contains(&key),
                "{key:?} not reachable from the keyboard"
            );
        }
        assert!(
            pressed_keys(&keyboard_only(|key| key == RETROK_W)).is_empty(),
            "keysym {RETROK_W} should be unused"
        );
    }

    #[test]
    fn retroarch_default_keyboard_bindings_agree_with_keyboard_table() {
        for (keysym, pad_button, guest) in [
            (RETROK_X, JOYPAD_A, MrpKey::LeftSoft),
            (RETROK_Z, JOYPAD_B, MrpKey::RightSoft),
            (RETROK_S, JOYPAD_X, MrpKey::Star),
            (RETROK_A, JOYPAD_Y, MrpKey::Pound),
            (RETROK_UP, JOYPAD_UP, MrpKey::Up),
            (RETROK_DOWN, JOYPAD_DOWN, MrpKey::Down),
            (RETROK_LEFT, JOYPAD_LEFT, MrpKey::Left),
            (RETROK_RIGHT, JOYPAD_RIGHT, MrpKey::Right),
            (RETROK_RETURN, JOYPAD_START, MrpKey::Ok),
        ] {
            assert_eq!(
                pressed_keys(&keyboard_only(|key| key == keysym)),
                [guest],
                "keyboard {keysym} should map to {guest:?}"
            );
            assert_eq!(
                pressed_keys(&pad_states(|id| id == pad_button)),
                [guest],
                "RetroPad {pad_button} should map to {guest:?}"
            );
            assert_eq!(
                pressed_keys(&combined_key_states(
                    |id| id == pad_button,
                    |_, _| 0,
                    |key| key == keysym,
                )),
                [guest],
                "pressing {keysym} through both routes should still yield {guest:?}"
            );
        }

        // RetroArch binds Q to RetroPad L, which is unused on its own.
        assert!(pressed_keys(&keyboard_only(|key| key == RETROK_Q)).is_empty());
        assert!(pressed_keys(&pad_states(|id| id == JOYPAD_L)).is_empty());
        assert!(pressed_keys(&combined_key_states(
            |id| id == JOYPAD_L,
            |_, _| 0,
            |key| key == RETROK_Q,
        ))
        .is_empty());
    }

    #[test]
    fn combined_input_is_the_union_of_retropad_and_keyboard() {
        let states = combined_key_states(
            |id| id == JOYPAD_START || id == JOYPAD_A,
            |_, _| 0,
            |key| key == RETROK_S || key == RETROK_UP,
        );
        assert_eq!(
            pressed_keys(&states),
            [MrpKey::Up, MrpKey::Ok, MrpKey::LeftSoft, MrpKey::Star]
        );

        // The same guest key from both routes stays a single entry.
        let states = combined_key_states(|id| id == JOYPAD_A, |_, _| 0, |key| key == RETROK_X);
        assert_eq!(pressed_keys(&states), [MrpKey::LeftSoft]);
    }

    #[test]
    fn input_descriptors_cover_used_retropad_buttons_and_pointer() {
        let descriptors = input_descriptors();
        let terminator = descriptors.last().unwrap();
        assert!(terminator.description.is_null());
        assert_eq!(terminator.device, DEVICE_NONE);

        let mut pad_ids: Vec<u32> = descriptors
            .iter()
            .filter(|descriptor| descriptor.device == DEVICE_JOYPAD)
            .map(|descriptor| descriptor.id)
            .collect();
        pad_ids.sort_unstable();
        assert_eq!(
            pad_ids,
            [
                JOYPAD_B,
                JOYPAD_Y,
                JOYPAD_START,
                JOYPAD_UP,
                JOYPAD_DOWN,
                JOYPAD_LEFT,
                JOYPAD_RIGHT,
                JOYPAD_A,
                JOYPAD_X,
                JOYPAD_L,
                JOYPAD_L3,
            ]
        );
        for (id, _) in JOYPAD_MAP {
            assert!(pad_ids.contains(id));
        }
        for unused in [JOYPAD_SELECT, JOYPAD_R, JOYPAD_L2, JOYPAD_R2, JOYPAD_R3] {
            assert!(!pad_ids.contains(&unused));
        }
        assert!(descriptors
            .iter()
            .any(|descriptor| descriptor.device == DEVICE_POINTER));

        let mut descriptions: Vec<String> = descriptors
            .iter()
            .filter(|descriptor| !descriptor.description.is_null())
            .map(|descriptor| unsafe { CStr::from_ptr(descriptor.description) })
            .map(|description| description.to_string_lossy().into_owned())
            .collect();
        let total = descriptions.len();
        descriptions.sort_unstable();
        descriptions.dedup();
        assert_eq!(descriptions.len(), total, "descriptor descriptions repeat");
    }

    #[test]
    fn geometry_notification_reports_the_presented_frame() {
        static GEOMETRY: Mutex<Option<(u32, u32)>> = Mutex::new(None);

        unsafe extern "C" fn capture_geometry(command: u32, data: *mut c_void) -> bool {
            if command != ENVIRONMENT_SET_GEOMETRY {
                return false;
            }
            let geometry = unsafe { &*data.cast::<GameGeometry>() };
            *GEOMETRY.lock().unwrap() = Some((geometry.base_width, geometry.base_height));
            true
        }

        let (_, height) = presented_size(240, 320, true, KeypadOrientation::Auto);
        notify_display_geometry(Some(capture_geometry), 240, height);
        assert_eq!(*GEOMETRY.lock().unwrap(), Some((240, 559)));
    }

    #[test]
    fn retro_run_submits_stereo_and_reset_clears_playback() {
        let content = sample_content();
        let emulator = MrpMachine::load(content.clone()).unwrap();
        {
            let mut core = core();
            core.content = content;
            core.set_emulator(emulator);
            core.audio.as_mut().unwrap().play_bgm(
                PcmClip {
                    sample_rate: AUDIO_SAMPLE_RATE,
                    channels: 2,
                    samples: vec![1234, -2345],
                },
                true,
            );
        }
        retro_set_audio_sample_batch(Some(capture_batch));
        retro_set_audio_sample(Some(capture_sample));
        retro_run();
        let frames = std::mem::take(&mut *CAPTURE.lock().unwrap());
        assert_eq!(frames.len(), 1600);
        assert!(frames.iter().all(|&frame| frame == [1234, -2345]));

        retro_set_audio_sample_batch(None);
        retro_run();
        assert_eq!(
            std::mem::take(&mut *CAPTURE.lock().unwrap()),
            [[1234, -2345]; 1600]
        );

        retro_reset();
        retro_run();
        assert_eq!(
            std::mem::take(&mut *CAPTURE.lock().unwrap()),
            [[0; 2]; 1600]
        );

        // Machine-level volume scales the submitted PCM through the same
        // libretro path a frontend hears: 50% halves, 0 mutes, and 100
        // restores the untouched samples.
        {
            let mut core = core();
            core.audio.as_mut().unwrap().play_bgm(
                PcmClip {
                    sample_rate: AUDIO_SAMPLE_RATE,
                    channels: 2,
                    samples: vec![1234, -2345],
                },
                true,
            );
            core.audio.as_mut().unwrap().set_volume(50);
        }
        retro_run();
        let frames = std::mem::take(&mut *CAPTURE.lock().unwrap());
        assert!(
            frames
                .iter()
                .all(|&[left, right]| (left == 616 || left == 617)
                    && (right == -1173 || right == -1172)),
            "50% volume: {frames:?}"
        );

        {
            let mut core = core();
            core.audio.as_mut().unwrap().set_volume(0);
        }
        retro_run();
        assert!(std::mem::take(&mut *CAPTURE.lock().unwrap())
            .iter()
            .all(|&frame| frame == [0, 0]));

        {
            let mut core = core();
            core.audio.as_mut().unwrap().set_volume(100);
        }
        retro_run();
        assert_eq!(
            std::mem::take(&mut *CAPTURE.lock().unwrap()),
            [[1234, -2345]; 1600]
        );

        retro_unload_game();
        retro_run();
        assert!(CAPTURE.lock().unwrap().is_empty());
        retro_set_audio_sample(None);
    }
}
