//! Core options surfaced to the frontend (RetroArch: Quick Menu → Core
//! Options). Values arrive as text, so reads parse, default, and clamp.

use std::ffi::{CStr, CString};
use std::ptr;

use crate::ffi::{
    EnvironmentCallback, RetroVariable, ENVIRONMENT_GET_VARIABLE, ENVIRONMENT_SET_VARIABLES,
};

pub const OPTION_VOLUME: &CStr = c"mrpemu_volume";
pub const OPTION_RESOLUTION: &CStr = c"mrpemu_resolution";
pub const OPTION_VIRTUAL_KEYPAD: &CStr = c"mrpemu_virtual_keypad";

/// A parsed snapshot of the core options the frontend reports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoreOptions {
    pub volume: u32,
    /// Explicit simulated screen size; `None` keeps the package's resolution
    /// database entry (or the 240x320 default).
    pub resolution: Option<(u16, u16)>,
    /// Whether the core draws its own phone keypad below the guest screen.
    pub virtual_keypad: bool,
}

impl Default for CoreOptions {
    fn default() -> Self {
        Self {
            volume: 100,
            resolution: None,
            virtual_keypad: false,
        }
    }
}

fn option_variables() -> [RetroVariable; 4] {
    [
        RetroVariable {
            key: OPTION_VOLUME.as_ptr(),
            value: c"Audio Volume (%); 100|90|80|70|60|50|40|30|20|10|0"
                .as_ptr()
                .cast_mut(),
        },
        RetroVariable {
            key: OPTION_RESOLUTION.as_ptr(),
            value: c"Resolution; Auto|240x320|240x400|320x480|480x800|320x240"
                .as_ptr()
                .cast_mut(),
        },
        RetroVariable {
            key: OPTION_VIRTUAL_KEYPAD.as_ptr(),
            value: c"Virtual Phone Keypad; disabled|enabled"
                .as_ptr()
                .cast_mut(),
        },
        RetroVariable {
            key: ptr::null(),
            value: ptr::null_mut(),
        },
    ]
}

/// Registers the option definitions with the frontend.
///
/// Uses the legacy `RETRO_ENVIRONMENT_SET_VARIABLES` interface, which every
/// libretro frontend supports; the payload below is already in its
/// "Description; value|value" form, default first.
pub fn set_core_options(callback: EnvironmentCallback) -> bool {
    let variables = option_variables();
    crate::call_environment(
        callback,
        ENVIRONMENT_SET_VARIABLES,
        variables.as_ptr().cast_mut().cast(),
    )
}

/// Reads one option value through the frontend; `None` when unset.
pub fn get_core_option(callback: EnvironmentCallback, key: &CStr) -> Option<String> {
    let key = CString::new(key.to_bytes()).ok()?;
    let mut variable = RetroVariable {
        key: key.as_ptr(),
        value: ptr::null_mut(),
    };
    if !crate::call_environment(
        callback,
        ENVIRONMENT_GET_VARIABLE,
        ptr::from_mut(&mut variable).cast(),
    ) {
        return None;
    }
    if variable.value.is_null() {
        return None;
    }
    Some(
        unsafe { CStr::from_ptr(variable.value) }
            .to_string_lossy()
            .into_owned(),
    )
}

/// Returns whether any option changed since the last poll.
pub fn core_options_changed(callback: EnvironmentCallback) -> bool {
    let mut updated = false;
    if crate::call_environment(
        callback,
        crate::ffi::ENVIRONMENT_GET_VARIABLE_UPDATE,
        ptr::from_mut(&mut updated).cast(),
    ) {
        updated
    } else {
        false
    }
}

/// Parses the frontend-reported values into a typed snapshot with defaults
/// and clamping: unset and malformed values fall back to the defaults, and
/// out-of-range numbers clamp instead of failing the run.
pub fn read_core_options(callback: EnvironmentCallback) -> CoreOptions {
    read_core_options_with(|key| get_core_option(callback, key))
}

/// The option parsing body, split out so tests can feed values without a
/// live frontend callback.
fn read_core_options_with(mut get: impl FnMut(&CStr) -> Option<String>) -> CoreOptions {
    let mut options = CoreOptions::default();
    if let Some(volume) = get(OPTION_VOLUME) {
        options.volume = volume.trim().parse::<u32>().unwrap_or(100).min(100);
    }
    if let Some(resolution) = get(OPTION_RESOLUTION) {
        options.resolution = parse_resolution(&resolution);
    }
    if let Some(keypad) = get(OPTION_VIRTUAL_KEYPAD) {
        options.virtual_keypad = keypad.trim().eq_ignore_ascii_case("enabled");
    }
    options
}

/// Parses `Auto` (or anything unrecognised) as no override, and
/// `WIDTHxHEIGHT` within a sane feature-phone range as an explicit size.
fn parse_resolution(value: &str) -> Option<(u16, u16)> {
    let value = value.trim();
    if value.eq_ignore_ascii_case("auto") || value.is_empty() {
        return None;
    }
    let normalized = value.replace(['×', 'x', 'X', '*'], " ");
    let mut parts = normalized.split_whitespace();
    let (Some(width), Some(height), None) = (parts.next(), parts.next(), parts.next()) else {
        return None;
    };
    let (Ok(width), Ok(height)) = (width.parse::<u16>(), height.parse::<u16>()) else {
        return None;
    };
    let in_range = |value: u16| (64..=1024).contains(&value);
    (in_range(width) && in_range(height)).then_some((width, height))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::c_void;
    use std::sync::Mutex;

    fn options(values: &'static [(&'static CStr, &'static str)]) -> CoreOptions {
        read_core_options_with(|key| {
            values
                .iter()
                .find(|(name, _)| *name == key)
                .map(|(_, value)| (*value).to_string())
        })
    }

    #[test]
    fn unset_options_fall_back_to_defaults() {
        let parsed = options(&[]);
        assert_eq!(parsed.volume, 100);
        assert_eq!(parsed.resolution, None, "Auto is the default");
        assert!(!parsed.virtual_keypad, "keypad is disabled by default");
    }

    #[test]
    fn reads_volume_and_resolution_values() {
        let parsed = options(&[(OPTION_VOLUME, "40"), (OPTION_RESOLUTION, "320x480")]);
        assert_eq!(parsed.volume, 40);
        assert_eq!(parsed.resolution, Some((320, 480)));
    }

    #[test]
    fn reads_the_virtual_keypad_option() {
        assert!(options(&[(OPTION_VIRTUAL_KEYPAD, "enabled")]).virtual_keypad);
        assert!(!options(&[(OPTION_VIRTUAL_KEYPAD, "disabled")]).virtual_keypad);
        assert!(options(&[(OPTION_VIRTUAL_KEYPAD, "ENABLED")]).virtual_keypad);
        assert!(!options(&[(OPTION_VIRTUAL_KEYPAD, "garbage")]).virtual_keypad);
    }

    #[test]
    fn accepts_the_multiplication_sign_and_x_variants() {
        for value in ["240×400", "240X400", "240*400", " 240 x 400 "] {
            assert_eq!(
                parse_resolution(value),
                Some((240, 400)),
                "should parse {value:?}"
            );
        }
    }

    #[test]
    fn malformed_or_out_of_range_resolutions_mean_auto() {
        for value in [
            "Auto", "auto", "", "wide", "320", "320x", "x480", "10x10", "2000x320",
        ] {
            assert_eq!(parse_resolution(value), None, "should reject {value:?}");
        }
    }

    #[test]
    fn out_of_range_volume_clamps() {
        assert_eq!(options(&[(OPTION_VOLUME, "250")]).volume, 100);
        assert_eq!(options(&[(OPTION_VOLUME, "abc")]).volume, 100);
    }

    type Captured = Option<(u32, Vec<(String, String)>)>;

    static CAPTURED: Mutex<Captured> = Mutex::new(None);

    unsafe extern "C" fn capture_environment(command: u32, data: *mut c_void) -> bool {
        let mut entries = Vec::new();
        if command == ENVIRONMENT_SET_VARIABLES && !data.is_null() {
            let mut variable = data.cast::<RetroVariable>();
            while !(*variable).key.is_null() {
                let key = CStr::from_ptr((*variable).key)
                    .to_string_lossy()
                    .into_owned();
                let value = if (*variable).value.is_null() {
                    String::new()
                } else {
                    CStr::from_ptr((*variable).value)
                        .to_string_lossy()
                        .into_owned()
                };
                entries.push((key, value));
                variable = variable.add(1);
            }
        }
        *CAPTURED
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some((command, entries));
        true
    }

    #[test]
    fn registers_options_through_legacy_set_variables() {
        assert!(set_core_options(Some(capture_environment)));

        let captured = CAPTURED
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .take()
            .expect("registration must call the frontend");
        assert_eq!(
            captured.0, 16,
            "must use legacy SET_VARIABLES; #49 is GET_FASTFORWARDING, not SET_CORE_OPTIONS"
        );

        let keys: Vec<&str> = captured.1.iter().map(|(key, _)| key.as_str()).collect();
        assert_eq!(
            keys,
            [
                "mrpemu_volume",
                "mrpemu_resolution",
                "mrpemu_virtual_keypad"
            ]
        );
        assert_eq!(
            captured.1[2]
                .1
                .split_once(';')
                .map(|(_, values)| values.trim()),
            Some("disabled|enabled"),
            "legacy format is 'Description; value|value' with the default first"
        );
    }
}
