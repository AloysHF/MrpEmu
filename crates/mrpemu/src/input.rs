//! Standalone keyboard-to-guest-key mapping.
//!
//! The layout and `--remap GUEST_KEY:KEY` syntax match the libretro core's
//! direct keyboard table: arrows move, Enter confirms, X and Z are the soft
//! keys, S is `*`, A is `#`, and the number row drives the digits. Every
//! guest key has exactly one host key and there are no alias bindings.

use std::str::FromStr;

use minifb::Key;
use mrpemu_core::MrpKey;

const DEFAULT_KEY_MAP: &[(MrpKey, Key)] = &[
    (MrpKey::Num0, Key::Key0),
    (MrpKey::Num1, Key::Key1),
    (MrpKey::Num2, Key::Key2),
    (MrpKey::Num3, Key::Key3),
    (MrpKey::Num4, Key::Key4),
    (MrpKey::Num5, Key::Key5),
    (MrpKey::Num6, Key::Key6),
    (MrpKey::Num7, Key::Key7),
    (MrpKey::Num8, Key::Key8),
    (MrpKey::Num9, Key::Key9),
    (MrpKey::LeftSoft, Key::X),
    (MrpKey::RightSoft, Key::Z),
    (MrpKey::Ok, Key::Enter),
    (MrpKey::Left, Key::Left),
    (MrpKey::Right, Key::Right),
    (MrpKey::Up, Key::Up),
    (MrpKey::Down, Key::Down),
    (MrpKey::Star, Key::S),
    (MrpKey::Pound, Key::A),
];

/// Every guest key driven by the standalone keyboard and gamepad.
pub(crate) const ALL_GUEST_KEYS: [MrpKey; 19] = [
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

/// One `--remap GUEST_KEY:KEY` entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct RemapSpec {
    guest_key: MrpKey,
    key: Key,
}

impl std::fmt::Display for RemapSpec {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            formatter,
            "{}:{}",
            guest_key_name(self.guest_key),
            key_name(self.key)
        )
    }
}

impl FromStr for RemapSpec {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let (guest_key, key) = value
            .split_once(':')
            .ok_or_else(|| "expected GUEST_KEY:KEY, for example enter:space".to_string())?;
        let guest_key = parse_guest_key(guest_key.trim())?;
        let key = parse_key(key.trim())?;
        Ok(Self { guest_key, key })
    }
}

/// Maps host keyboard state onto guest keys using the default table plus
/// any user-supplied remappings.
pub(crate) struct KeyboardMapper {
    mappings: Vec<(MrpKey, Key)>,
}

impl KeyboardMapper {
    pub(crate) fn new(remappings: &[RemapSpec]) -> Self {
        let mut mappings = DEFAULT_KEY_MAP.to_vec();
        for remapping in remappings {
            if let Some((_, key)) = mappings
                .iter_mut()
                .find(|(guest_key, _)| *guest_key == remapping.guest_key)
            {
                *key = remapping.key;
            }
        }
        Self { mappings }
    }

    /// Guest keys currently held on the host keyboard.
    pub(crate) fn pressed_keys(&self, is_key_down: impl Fn(Key) -> bool) -> Vec<MrpKey> {
        let mut keys = Vec::new();
        for &(guest_key, host_key) in &self.mappings {
            if is_key_down(host_key) {
                keys.push(guest_key);
            }
        }
        keys
    }
}

fn parse_guest_key(name: &str) -> Result<MrpKey, String> {
    match name.to_ascii_lowercase().as_str() {
        "0" => Ok(MrpKey::Num0),
        "1" => Ok(MrpKey::Num1),
        "2" => Ok(MrpKey::Num2),
        "3" => Ok(MrpKey::Num3),
        "4" => Ok(MrpKey::Num4),
        "5" => Ok(MrpKey::Num5),
        "6" => Ok(MrpKey::Num6),
        "7" => Ok(MrpKey::Num7),
        "8" => Ok(MrpKey::Num8),
        "9" => Ok(MrpKey::Num9),
        "q" => Ok(MrpKey::LeftSoft),
        "e" => Ok(MrpKey::RightSoft),
        "enter" => Ok(MrpKey::Ok),
        "left" => Ok(MrpKey::Left),
        "right" => Ok(MrpKey::Right),
        "up" => Ok(MrpKey::Up),
        "down" => Ok(MrpKey::Down),
        "n" => Ok(MrpKey::Star),
        "m" => Ok(MrpKey::Pound),
        _ => Err(format!(
            "unknown guest key '{name}'; expected 0-9, q, e, enter, left, right, up, down, n, or m"
        )),
    }
}

fn guest_key_name(guest_key: MrpKey) -> &'static str {
    match guest_key {
        MrpKey::Num0 => "0",
        MrpKey::Num1 => "1",
        MrpKey::Num2 => "2",
        MrpKey::Num3 => "3",
        MrpKey::Num4 => "4",
        MrpKey::Num5 => "5",
        MrpKey::Num6 => "6",
        MrpKey::Num7 => "7",
        MrpKey::Num8 => "8",
        MrpKey::Num9 => "9",
        MrpKey::LeftSoft => "q",
        MrpKey::RightSoft => "e",
        MrpKey::Ok => "enter",
        MrpKey::Left => "left",
        MrpKey::Right => "right",
        MrpKey::Up => "up",
        MrpKey::Down => "down",
        MrpKey::Star => "n",
        MrpKey::Pound => "m",
    }
}

fn key_name(key: Key) -> &'static str {
    match key {
        Key::Key0 => "0",
        Key::Key1 => "1",
        Key::Key2 => "2",
        Key::Key3 => "3",
        Key::Key4 => "4",
        Key::Key5 => "5",
        Key::Key6 => "6",
        Key::Key7 => "7",
        Key::Key8 => "8",
        Key::Key9 => "9",
        Key::A => "a",
        Key::B => "b",
        Key::C => "c",
        Key::D => "d",
        Key::E => "e",
        Key::F => "f",
        Key::G => "g",
        Key::H => "h",
        Key::I => "i",
        Key::J => "j",
        Key::K => "k",
        Key::L => "l",
        Key::M => "m",
        Key::N => "n",
        Key::O => "o",
        Key::P => "p",
        Key::Q => "q",
        Key::R => "r",
        Key::S => "s",
        Key::T => "t",
        Key::U => "u",
        Key::V => "v",
        Key::W => "w",
        Key::X => "x",
        Key::Y => "y",
        Key::Z => "z",
        Key::F1 => "f1",
        Key::F2 => "f2",
        Key::F3 => "f3",
        Key::F4 => "f4",
        Key::F5 => "f5",
        Key::F6 => "f6",
        Key::F7 => "f7",
        Key::F8 => "f8",
        Key::F9 => "f9",
        Key::F10 => "f10",
        Key::F11 => "f11",
        Key::F12 => "f12",
        Key::Up => "up",
        Key::Down => "down",
        Key::Left => "left",
        Key::Right => "right",
        Key::Space => "space",
        Key::Enter => "enter",
        Key::Backspace => "backspace",
        Key::Tab => "tab",
        Key::Delete => "delete",
        Key::Home => "home",
        Key::End => "end",
        Key::PageUp => "pageup",
        Key::PageDown => "pagedown",
        Key::LeftShift => "leftshift",
        Key::RightShift => "rightshift",
        Key::LeftCtrl => "leftctrl",
        Key::RightCtrl => "rightctrl",
        Key::LeftAlt => "leftalt",
        Key::RightAlt => "rightalt",
        _ => "?",
    }
}

fn parse_key(name: &str) -> Result<Key, String> {
    let normalized = name.to_ascii_lowercase();
    let key = match normalized.as_str() {
        "a" => Key::A,
        "b" => Key::B,
        "c" => Key::C,
        "d" => Key::D,
        "e" => Key::E,
        "f" => Key::F,
        "g" => Key::G,
        "h" => Key::H,
        "i" => Key::I,
        "j" => Key::J,
        "k" => Key::K,
        "l" => Key::L,
        "m" => Key::M,
        "n" => Key::N,
        "o" => Key::O,
        "p" => Key::P,
        "q" => Key::Q,
        "r" => Key::R,
        "s" => Key::S,
        "t" => Key::T,
        "u" => Key::U,
        "v" => Key::V,
        "w" => Key::W,
        "x" => Key::X,
        "y" => Key::Y,
        "z" => Key::Z,
        "0" => Key::Key0,
        "1" => Key::Key1,
        "2" => Key::Key2,
        "3" => Key::Key3,
        "4" => Key::Key4,
        "5" => Key::Key5,
        "6" => Key::Key6,
        "7" => Key::Key7,
        "8" => Key::Key8,
        "9" => Key::Key9,
        "f1" => Key::F1,
        "f2" => Key::F2,
        "f3" => Key::F3,
        "f4" => Key::F4,
        "f5" => Key::F5,
        "f6" => Key::F6,
        "f7" => Key::F7,
        "f8" => Key::F8,
        "f9" => Key::F9,
        "f10" => Key::F10,
        "f11" => Key::F11,
        "f12" => Key::F12,
        "up" => Key::Up,
        "down" => Key::Down,
        "left" => Key::Left,
        "right" => Key::Right,
        "space" => Key::Space,
        "enter" | "return" => Key::Enter,
        "backspace" => Key::Backspace,
        "tab" => Key::Tab,
        "delete" => Key::Delete,
        "home" => Key::Home,
        "end" => Key::End,
        "pageup" => Key::PageUp,
        "pagedown" => Key::PageDown,
        "leftshift" => Key::LeftShift,
        "rightshift" => Key::RightShift,
        "leftctrl" => Key::LeftCtrl,
        "rightctrl" => Key::RightCtrl,
        "leftalt" => Key::LeftAlt,
        "rightalt" => Key::RightAlt,
        "escape" | "esc" => {
            return Err("escape is reserved for exiting the standalone emulator".to_string());
        }
        _ => return Err(format!("unknown key '{name}'")),
    };
    Ok(key)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn remap(value: &str) -> RemapSpec {
        value.parse().unwrap()
    }

    #[test]
    fn default_mapping_assigns_each_guest_key_exactly_one_host_key() {
        assert_eq!(DEFAULT_KEY_MAP.len(), ALL_GUEST_KEYS.len());
        let mut guests = Vec::new();
        let mut host_keys = Vec::new();
        for &(guest, key) in DEFAULT_KEY_MAP {
            assert!(
                !guests.contains(&guest),
                "{guest:?} is mapped to more than one host key"
            );
            assert!(
                !host_keys.contains(&key),
                "{key:?} is mapped to more than one guest key"
            );
            guests.push(guest);
            host_keys.push(key);
        }
        for guest in ALL_GUEST_KEYS {
            assert!(guests.contains(&guest), "{guest:?} is not mapped");
        }
    }

    #[test]
    fn default_mapping_matches_the_documented_layout() {
        let mapper = KeyboardMapper::new(&[]);
        for (key, guest) in [
            (Key::Up, MrpKey::Up),
            (Key::Down, MrpKey::Down),
            (Key::Left, MrpKey::Left),
            (Key::Right, MrpKey::Right),
            (Key::Enter, MrpKey::Ok),
            (Key::X, MrpKey::LeftSoft),
            (Key::Z, MrpKey::RightSoft),
            (Key::S, MrpKey::Star),
            (Key::A, MrpKey::Pound),
            (Key::Key0, MrpKey::Num0),
            (Key::Key1, MrpKey::Num1),
            (Key::Key2, MrpKey::Num2),
            (Key::Key3, MrpKey::Num3),
            (Key::Key4, MrpKey::Num4),
            (Key::Key5, MrpKey::Num5),
            (Key::Key6, MrpKey::Num6),
            (Key::Key7, MrpKey::Num7),
            (Key::Key8, MrpKey::Num8),
            (Key::Key9, MrpKey::Num9),
        ] {
            assert_eq!(
                mapper.pressed_keys(|pressed| pressed == key),
                [guest],
                "{key:?} should map to {guest:?}"
            );
        }
    }

    #[test]
    fn unused_host_keys_produce_no_guest_key() {
        let mapper = KeyboardMapper::new(&[]);
        for key in [
            Key::W,
            Key::RightShift,
            Key::Q,
            Key::NumPadAsterisk,
            Key::NumPadSlash,
        ] {
            assert!(
                mapper.pressed_keys(|pressed| pressed == key).is_empty(),
                "{key:?} should be unused"
            );
        }
    }

    #[test]
    fn remapping_replaces_the_default_keys() {
        let mapper = KeyboardMapper::new(&[remap("enter:space")]);
        assert_eq!(mapper.pressed_keys(|key| key == Key::Space), [MrpKey::Ok]);
        assert!(mapper.pressed_keys(|key| key == Key::Enter).is_empty());
    }

    #[test]
    fn last_duplicate_remapping_wins() {
        let mapper = KeyboardMapper::new(&[remap("enter:space"), remap("enter:backspace")]);
        assert!(mapper.pressed_keys(|key| key == Key::Space).is_empty());
        assert_eq!(
            mapper.pressed_keys(|key| key == Key::Backspace),
            [MrpKey::Ok]
        );
    }

    #[test]
    fn parser_accepts_all_guest_key_names() {
        for name in [
            "0", "1", "9", "q", "e", "enter", "left", "right", "up", "down", "n", "m",
        ] {
            assert!(format!("{name}:space").parse::<RemapSpec>().is_ok());
        }
    }

    #[test]
    fn parser_rejects_invalid_specs_and_reserved_escape() {
        assert!("enter".parse::<RemapSpec>().is_err());
        assert!("a:space".parse::<RemapSpec>().is_err());
        assert!("enter:not-a-key".parse::<RemapSpec>().is_err());
        assert!("enter:escape".parse::<RemapSpec>().is_err());
        assert!("enter:esc".parse::<RemapSpec>().is_err());
    }
}
