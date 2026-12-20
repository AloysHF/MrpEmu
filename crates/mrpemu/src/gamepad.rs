//! Physical gamepad-to-guest-key mapping via gilrs.
//!
//! The layout mirrors the libretro core's RetroPad mapping one-to-one: D-pad
//! and sticks move, South/East/Start confirm, North plus the left shoulder is
//! the left soft key, West plus the right shoulder is the right soft key, L2
//! fires `*`, R2 fires `#`, and holding Select engages the number layer.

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

    // Number layer: directions are 1-4 (up, down, left, right), face buttons
    // are 5-8 (East, South, North, West), Start is 9, and either shoulder is
    // 0. Select suppresses normal keys while held and sends nothing alone.
    if is_pressed(Button::Select) {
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
        push(is_pressed(Button::East), MrpKey::Num5);
        push(is_pressed(Button::South), MrpKey::Num6);
        push(is_pressed(Button::North), MrpKey::Num7);
        push(is_pressed(Button::West), MrpKey::Num8);
        push(is_pressed(Button::Start), MrpKey::Num9);
        push(
            is_pressed(Button::LeftTrigger) || is_pressed(Button::RightTrigger),
            MrpKey::Num0,
        );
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
    // A/B/Start all confirm.
    if is_pressed(Button::South) || is_pressed(Button::East) || is_pressed(Button::Start) {
        keys.push(MrpKey::Ok);
    }
    // X plus the left shoulder duplicate the left soft key.
    if is_pressed(Button::North) || is_pressed(Button::LeftTrigger) {
        keys.push(MrpKey::LeftSoft);
    }
    // Y plus the right shoulder duplicate the right soft key.
    if is_pressed(Button::West) || is_pressed(Button::RightTrigger) {
        keys.push(MrpKey::RightSoft);
    }
    if is_pressed(Button::LeftTrigger2) {
        keys.push(MrpKey::Star);
    }
    if is_pressed(Button::RightTrigger2) {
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

    fn none_pressed(_button: Button) -> bool {
        false
    }

    fn zero_axis(_axis: Axis) -> f32 {
        0.0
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
    fn face_buttons_and_shoulders_follow_retropad_layout() {
        assert_eq!(
            map_guest_keys(|b| b == Button::South, zero_axis),
            [MrpKey::Ok]
        );
        assert_eq!(
            map_guest_keys(|b| b == Button::East, zero_axis),
            [MrpKey::Ok]
        );
        assert_eq!(
            map_guest_keys(|b| b == Button::Start, zero_axis),
            [MrpKey::Ok]
        );
        assert_eq!(
            map_guest_keys(|b| b == Button::North, zero_axis),
            [MrpKey::LeftSoft]
        );
        assert_eq!(
            map_guest_keys(|b| b == Button::LeftTrigger, zero_axis),
            [MrpKey::LeftSoft]
        );
        assert_eq!(
            map_guest_keys(|b| b == Button::West, zero_axis),
            [MrpKey::RightSoft]
        );
        assert_eq!(
            map_guest_keys(|b| b == Button::RightTrigger, zero_axis),
            [MrpKey::RightSoft]
        );
    }

    #[test]
    fn triggers_map_to_star_and_pound() {
        assert_eq!(
            map_guest_keys(|b| b == Button::LeftTrigger2, zero_axis),
            [MrpKey::Star]
        );
        assert_eq!(
            map_guest_keys(|b| b == Button::RightTrigger2, zero_axis),
            [MrpKey::Pound]
        );
    }

    #[test]
    fn number_layer_maps_digits() {
        for (button, digit) in [
            (Button::DPadUp, MrpKey::Num1),
            (Button::DPadDown, MrpKey::Num2),
            (Button::DPadLeft, MrpKey::Num3),
            (Button::DPadRight, MrpKey::Num4),
            (Button::East, MrpKey::Num5),
            (Button::South, MrpKey::Num6),
            (Button::North, MrpKey::Num7),
            (Button::West, MrpKey::Num8),
            (Button::Start, MrpKey::Num9),
            (Button::LeftTrigger, MrpKey::Num0),
            (Button::RightTrigger, MrpKey::Num0),
        ] {
            assert_eq!(
                map_guest_keys(|b| b == Button::Select || b == button, zero_axis),
                [digit],
                "{button:?} should map to {digit:?}"
            );
        }
    }

    #[test]
    fn number_layer_suppresses_normal_keys_and_select_is_pure_modifier() {
        assert_eq!(
            map_guest_keys(|b| b == Button::Select || b == Button::North, zero_axis),
            [MrpKey::Num7]
        );
        assert!(map_guest_keys(|b| b == Button::Select, zero_axis).is_empty());
    }

    #[test]
    fn every_guest_key_is_reachable_from_the_pad() {
        let buttons = [
            Button::DPadUp,
            Button::DPadDown,
            Button::DPadLeft,
            Button::DPadRight,
            Button::South,
            Button::East,
            Button::North,
            Button::West,
            Button::Start,
            Button::Select,
            Button::LeftTrigger,
            Button::RightTrigger,
            Button::LeftTrigger2,
            Button::RightTrigger2,
        ];
        let mut reached = Vec::new();
        for button in buttons {
            for keys in [
                map_guest_keys(|b| b == button, zero_axis),
                map_guest_keys(|b| b == Button::Select || b == button, zero_axis),
            ] {
                for key in keys {
                    if !reached.contains(&key) {
                        reached.push(key);
                    }
                }
            }
        }
        for key in ALL_KEYS {
            assert!(reached.contains(&key), "{key:?} not reachable from the pad");
        }
    }
}
