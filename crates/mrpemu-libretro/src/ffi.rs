//! Raw libretro ABI types and constants used by the core.

use std::ffi::{c_char, c_void};

pub const API_VERSION: u32 = 1;
pub const REGION_NTSC: u32 = 0;

pub const ENVIRONMENT_GET_SYSTEM_DIRECTORY: u32 = 9;
pub const ENVIRONMENT_GET_VARIABLE: u32 = 15;
pub const ENVIRONMENT_SET_VARIABLES: u32 = 16;
pub const ENVIRONMENT_GET_VARIABLE_UPDATE: u32 = 17;
pub const ENVIRONMENT_SET_CORE_OPTIONS: u32 = 53;
pub const ENVIRONMENT_GET_SAVE_DIRECTORY: u32 = 31;
pub const ENVIRONMENT_SET_PIXEL_FORMAT: u32 = 10;
pub const ENVIRONMENT_SET_INPUT_DESCRIPTORS: u32 = 11;
pub const ENVIRONMENT_SET_SUPPORT_NO_GAME: u32 = 18;
pub const ENVIRONMENT_SET_GEOMETRY: u32 = 37;
/// Private extension shared with frontends: ask which way the host display is
/// oriented. `data` points to a `u32` filled with 0 for portrait and 1 for
/// landscape. Frontends without support return false, leaving the keypad
/// layout on the guest screen aspect ratio.
pub const ENVIRONMENT_GET_HOST_ORIENTATION: u32 = 0x2_0000 | 1;
#[cfg(not(target_os = "emscripten"))]
pub const ENVIRONMENT_GET_LOG_INTERFACE: u32 = 27;

pub const LOG_DEBUG: u32 = 0;
pub const LOG_INFO: u32 = 1;
pub const LOG_WARN: u32 = 2;
pub const LOG_ERROR: u32 = 3;

pub const PIXEL_FORMAT_RGB565: u32 = 2;
pub const DEVICE_NONE: u32 = 0;
pub const DEVICE_JOYPAD: u32 = 1;
pub const DEVICE_KEYBOARD: u32 = 3;
pub const DEVICE_ANALOG: u32 = 5;
pub const DEVICE_POINTER: u32 = 6;

pub const JOYPAD_B: u32 = 0;
pub const JOYPAD_Y: u32 = 1;
pub const JOYPAD_SELECT: u32 = 2;
pub const JOYPAD_START: u32 = 3;
pub const JOYPAD_UP: u32 = 4;
pub const JOYPAD_DOWN: u32 = 5;
pub const JOYPAD_LEFT: u32 = 6;
pub const JOYPAD_RIGHT: u32 = 7;
pub const JOYPAD_A: u32 = 8;
pub const JOYPAD_X: u32 = 9;
pub const JOYPAD_L: u32 = 10;
pub const JOYPAD_R: u32 = 11;
pub const JOYPAD_L2: u32 = 12;
pub const JOYPAD_R2: u32 = 13;
pub const JOYPAD_L3: u32 = 14;
pub const JOYPAD_R3: u32 = 15;

pub const ANALOG_INDEX_LEFT: u32 = 0;
pub const ANALOG_INDEX_RIGHT: u32 = 1;
pub const ANALOG_X: u32 = 0;
pub const ANALOG_Y: u32 = 1;

/// Keyboard keysyms used by `RETRO_DEVICE_KEYBOARD` (SDL 1.2-compatible).
pub const RETROK_RETURN: u32 = 13;
pub const RETROK_0: u32 = 48;
pub const RETROK_1: u32 = 49;
pub const RETROK_2: u32 = 50;
pub const RETROK_3: u32 = 51;
pub const RETROK_4: u32 = 52;
pub const RETROK_5: u32 = 53;
pub const RETROK_6: u32 = 54;
pub const RETROK_7: u32 = 55;
pub const RETROK_8: u32 = 56;
pub const RETROK_9: u32 = 57;
pub const RETROK_A: u32 = 97;
pub const RETROK_Q: u32 = 113;
pub const RETROK_S: u32 = 115;
pub const RETROK_W: u32 = 119;
pub const RETROK_X: u32 = 120;
pub const RETROK_Z: u32 = 122;
pub const RETROK_UP: u32 = 273;
pub const RETROK_DOWN: u32 = 274;
pub const RETROK_RIGHT: u32 = 275;
pub const RETROK_LEFT: u32 = 276;

/// `RETRO_ENVIRONMENT_GET_VARIABLE` / `RETRO_ENVIRONMENT_SET_VARIABLES`
/// payload: the core fills `key` (for reads, pointing at core-owned text);
/// the frontend points `value` at its own storage on read.
#[repr(C)]
pub struct RetroVariable {
    pub key: *const c_char,
    pub value: *mut c_char,
}

pub const POINTER_X: u32 = 0;
pub const POINTER_Y: u32 = 1;
pub const POINTER_PRESSED: u32 = 2;

pub type EnvironmentCallback = Option<unsafe extern "C" fn(u32, *mut c_void) -> bool>;
pub type VideoRefreshCallback = Option<unsafe extern "C" fn(*const c_void, u32, u32, usize)>;
pub type AudioSampleCallback = Option<unsafe extern "C" fn(i16, i16)>;
pub type AudioSampleBatchCallback = Option<unsafe extern "C" fn(*const i16, usize) -> usize>;
pub type InputPollCallback = Option<unsafe extern "C" fn()>;
pub type InputStateCallback = Option<unsafe extern "C" fn(u32, u32, u32, u32) -> i16>;

/// Frontend log sink obtained through `RETRO_ENVIRONMENT_GET_LOG_INTERFACE`.
///
/// libretro declares it C-variadic, but over wasm the callee signature
/// carries a hidden varargs pointer, so calling it from Rust traps with
/// "function signature mismatch". Emscripten builds log to stderr instead
/// and never touch the callback.
#[cfg(not(target_os = "emscripten"))]
pub type LogCallback = Option<unsafe extern "C" fn(u32, *const c_char)>;

/// Sink the frontend fills in for `RETRO_ENVIRONMENT_GET_LOG_INTERFACE`.
#[cfg(not(target_os = "emscripten"))]
#[repr(C)]
pub struct LogCallbackStruct {
    pub log: LogCallback,
}

#[repr(C)]
pub struct SystemInfo {
    pub library_name: *const c_char,
    pub library_version: *const c_char,
    pub valid_extensions: *const c_char,
    pub need_fullpath: bool,
    pub block_extract: bool,
}

#[repr(C)]
pub struct GameGeometry {
    pub base_width: u32,
    pub base_height: u32,
    pub max_width: u32,
    pub max_height: u32,
    pub aspect_ratio: f32,
}

#[repr(C)]
pub struct SystemTiming {
    pub fps: f64,
    pub sample_rate: f64,
}

#[repr(C)]
pub struct SystemAvInfo {
    pub geometry: GameGeometry,
    pub timing: SystemTiming,
}

#[repr(C)]
pub struct GameInfo {
    pub path: *const c_char,
    pub data: *const c_void,
    pub size: usize,
    pub meta: *const c_char,
}

#[repr(C)]
pub struct InputDescriptor {
    pub port: u32,
    pub device: u32,
    pub index: u32,
    pub id: u32,
    pub description: *const c_char,
}
