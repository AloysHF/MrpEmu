//! Physical gamepad-to-guest-key mapping via gilrs.
//!
//! The layout mirrors the libretro core's RetroPad mapping one-to-one: D-pad
//! and sticks move, Start confirms, South/East are the soft keys, North/West
//! are `*`/`#`, and holding the left stick click (L3) engages the number
//! layer. In the number layer, directions type 1–4, the face buttons type
//! 5–8, Start types 9, and the left shoulder (L) types 0. L3 alone and the
//! remaining buttons emit no guest key.

use gilrs::{Axis, Button, EventType, Gilrs};
use mrpemu_core::input::MrpKey;

const STICK_DEADZONE: f32 = 0.5;

/// Polls the first connected physical gamepad and maps it onto phone keys.
pub(crate) struct GamepadMapper {
    gilrs: Option<Gilrs>,
}

impl GamepadMapper {
    pub(crate) fn new() -> Self {
        let gilrs = match Gilrs::new() {
            Ok(gilrs) => {
                log::info!("Gamepad support enabled");
                Some(gilrs)
            }
            Err(error) => {
                log::warn!("Gamepad support unavailable: {error}");
                None
            }
        };
        Self { gilrs }
    }

    /// Guest keys currently held on the first connected pad.
    pub(crate) fn pressed_keys(&mut self) -> Vec<MrpKey> {
        let Some(gilrs) = self.gilrs.as_mut() else {
            return Vec::new();
        };

        while let Some(event) = gilrs.next_event() {
            match event.event {
                EventType::Connected => {
                    log::info!("Gamepad connected: {}", gilrs.gamepad(event.id).name());
                }
                EventType::Disconnected => {
                    log::info!("Gamepad disconnected: {}", event.id);
                }
                _ => {}
            }
        }

        for (_id, gamepad) in gilrs.gamepads() {
            if !gamepad.is_connected() {
                continue;
            }
            return map_guest_keys(
                |button| gamepad.is_pressed(button),
                |axis| gamepad.value(axis),
            );
        }
        Vec::new()
    }
}

/// Maps pad buttons and axes onto guest keys.
fn map_guest_keys(is_pressed: impl Fn(Button) -> bool, axis: impl Fn(Axis) -> f32) -> Vec<MrpKey> {
    let stick_up =
        axis(Axis::LeftStickY) > STICK_DEADZONE || axis(Axis::RightStickY) > STICK_DEADZONE;
    let stick_down =
        axis(Axis::LeftStickY) < -STICK_DEADZONE || axis(Axis::RightStickY) < -STICK_DEADZONE;
    let stick_left =
        axis(Axis::LeftStickX) < -STICK_DEADZONE || axis(Axis::RightStickX) < -STICK_DEADZONE;
    let stick_right =
        axis(Axis::LeftStickX) > STICK_DEADZONE || axis(Axis::RightStickX) > STICK_DEADZONE;

    let up = is_pressed(Button::DPadUp) || stick_up;
    let down = is_pressed(Button::DPadDown) || stick_down;
    let left = is_pressed(Button::DPadLeft) || stick_left;
    let right = is_pressed(Button::DPadRight) || stick_right;

    // Number layer: L3 suppresses the normal pad keys while held. Directions
    // are 1-4 (up, down, left, right), face buttons are 5-8 (South, East,
    // North, West), Start is 9, and L (LeftTrigger) is 0.
    if is_pressed(Button::LeftThumb) {
        let mut digits = Vec::new();
        let mut push = |pressed: bool, digit: MrpKey| {
            if pressed {
                digits.push(digit);
            }
        };
        push(up, MrpKey::Num1);
        push(down, MrpKey::Num2);
        push(left, MrpKey::Num3);
        push(right, MrpKey::Num4);
        push(is_pressed(Button::South), MrpKey::Num5);
        push(is_pressed(Button::East), MrpKey::Num6);
        push(is_pressed(Button::North), MrpKey::Num7);
        push(is_pressed(Button::West), MrpKey::Num8);
        push(is_pressed(Button::Start), MrpKey::Num9);
        push(is_pressed(Button::LeftTrigger), MrpKey::Num0);
        digits.sort_unstable();
        digits.dedup();
        return digits;
    }

    let mut keys = Vec::new();
    if up {
        keys.push(MrpKey::Up);
    }
    if down {
        keys.push(MrpKey::Down);
    }
    if left {
        keys.push(MrpKey::Left);
    }
    if right {
        keys.push(MrpKey::Right);
    }
    if is_pressed(Button::Start) {
        keys.push(MrpKey::Ok);
    }
    if is_pressed(Button::South) {
        keys.push(MrpKey::LeftSoft);
    }
    if is_pressed(Button::East) {
        keys.push(MrpKey::RightSoft);
    }
    if is_pressed(Button::North) {
        keys.push(MrpKey::Star);
    }
    if is_pressed(Button::West) {
        keys.push(MrpKey::Pound);
    }
    keys
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL_KEYS: [MrpKey; 19] = [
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

    /// The single button or L3 chord that produces each guest key.
    const PAD_ROUTES: &[(MrpKey, &[Button])] = &[
        (MrpKey::Up, &[Button::DPadUp]),
        (MrpKey::Down, &[Button::DPadDown]),
        (MrpKey::Left, &[Button::DPadLeft]),
        (MrpKey::Right, &[Button::DPadRight]),
        (MrpKey::Ok, &[Button::Start]),
        (MrpKey::LeftSoft, &[Button::South]),
        (MrpKey::RightSoft, &[Button::East]),
        (MrpKey::Star, &[Button::North]),
        (MrpKey::Pound, &[Button::West]),
        (MrpKey::Num1, &[Button::LeftThumb, Button::DPadUp]),
        (MrpKey::Num2, &[Button::LeftThumb, Button::DPadDown]),
        (MrpKey::Num3, &[Button::LeftThumb, Button::DPadLeft]),
        (MrpKey::Num4, &[Button::LeftThumb, Button::DPadRight]),
        (MrpKey::Num5, &[Button::LeftThumb, Button::South]),
        (MrpKey::Num6, &[Button::LeftThumb, Button::East]),
        (MrpKey::Num7, &[Button::LeftThumb, Button::North]),
        (MrpKey::Num8, &[Button::LeftThumb, Button::West]),
        (MrpKey::Num9, &[Button::LeftThumb, Button::Start]),
        (MrpKey::Num0, &[Button::LeftThumb, Button::LeftTrigger]),
    ];

    fn none_pressed(_button: Button) -> bool {
        false
    }

    fn zero_axis(_axis: Axis) -> f32 {
        0.0
    }

    fn map_buttons(buttons: &[Button]) -> Vec<MrpKey> {
        map_guest_keys(|button| buttons.contains(&button), zero_axis)
    }

    #[test]
    fn idle_pad_reports_no_keys() {
        assert!(map_guest_keys(none_pressed, zero_axis).is_empty());
    }

    #[test]
    fn sticks_past_deadzone_map_to_directions() {
        let keys = map_guest_keys(none_pressed, |axis| match axis {
            Axis::LeftStickY => 0.8,
            Axis::LeftStickX => -0.9,
            _ => 0.0,
        });
        assert_eq!(keys, [MrpKey::Up, MrpKey::Left]);
    }

    #[test]
    fn every_guest_key_has_exactly_one_button_or_chord() {
        assert_eq!(PAD_ROUTES.len(), ALL_KEYS.len());
        let mut seen_keys = Vec::new();
        let mut seen_combos: Vec<&[Button]> = Vec::new();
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
                map_buttons(combo),
                [guest],
                "{combo:?} should map to {guest:?}"
            );
        }
        for key in ALL_KEYS {
            assert!(
                seen_keys.contains(&key),
                "{key:?} not reachable from the pad"
            );
        }
    }

    #[test]
    fn unused_buttons_produce_no_keys() {
        for buttons in [
            vec![Button::RightTrigger],
            vec![Button::Select],
            vec![Button::LeftTrigger2],
            vec![Button::RightTrigger2],
            vec![Button::RightThumb],
            vec![Button::Mode],
            vec![Button::C],
            vec![Button::Z],
            vec![Button::LeftTrigger],
            vec![Button::LeftThumb],
            vec![Button::LeftThumb, Button::RightTrigger],
            vec![Button::LeftThumb, Button::Select],
            vec![Button::LeftThumb, Button::LeftTrigger2],
            vec![Button::LeftThumb, Button::RightTrigger2],
            vec![Button::LeftThumb, Button::RightThumb],
        ] {
            assert!(
                map_buttons(&buttons).is_empty(),
                "{buttons:?} should produce no guest key"
            );
        }
    }

    #[test]
    fn number_layer_suppresses_normal_keys_and_l3_is_a_pure_modifier() {
        assert_eq!(
            map_buttons(&[Button::LeftThumb, Button::North]),
            [MrpKey::Num7]
        );
        assert_eq!(
            map_buttons(&[Button::LeftThumb, Button::DPadUp, Button::South]),
            [MrpKey::Num1, MrpKey::Num5]
        );
    }
}
