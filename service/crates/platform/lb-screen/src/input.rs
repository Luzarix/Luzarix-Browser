//! What the screen window reports: mouse and keyboard events in the window's pixels, keys as DOM `code` values (the
//! profile's keyboard layout then decides the character, so typing follows the profile, not this computer).

/// A mouse button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    /// Main button.
    Left,
    /// Wheel button.
    Middle,
    /// Secondary button.
    Right,
}

/// Modifier keys held during an event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Modifiers {
    /// Shift.
    pub shift: bool,
    /// Control.
    pub control: bool,
    /// Alt.
    pub alt: bool,
    /// Windows key.
    pub meta: bool,
}

/// A point of the window's client area, physical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Point {
    /// From the left edge.
    pub x: i32,
    /// From the top edge.
    pub y: i32,
}

/// An input event of the screen window.
#[derive(Debug, Clone, PartialEq)]
pub enum ScreenInput {
    /// The pointer moved.
    Move(Point, Modifiers),
    /// A button went down; the count is 2 on a double click.
    Down(Point, Button, u8, Modifiers),
    /// A button went up.
    Up(Point, Button, Modifiers),
    /// The wheel turned: horizontal and vertical deltas in CSS-like pixels, 100 per notch as Chrome on Windows
    /// scrolls, positive = right / down.
    Wheel(Point, f64, f64, Modifiers),
    /// A key went down (true) or up; the DOM `code` of the physical key.
    Key(bool, &'static str, Modifiers),
}

/// Pixels of one wheel notch (`WHEEL_DELTA` = 120).
pub const NOTCH_PIXELS: f64 = 100.0;

/// The wheel delta of a `WM_MOUSEWHEEL` value: up is negative in the DOM.
pub fn wheel_pixels(raw: i16) -> f64 {
    -f64::from(raw) / 120.0 * NOTCH_PIXELS
}

/// DOM `code` of keys by their set-1 scan code, without the extended prefix.
const PLAIN: [(u32, &str); 84] = [
    (0x01, "Escape"),
    (0x02, "Digit1"),
    (0x03, "Digit2"),
    (0x04, "Digit3"),
    (0x05, "Digit4"),
    (0x06, "Digit5"),
    (0x07, "Digit6"),
    (0x08, "Digit7"),
    (0x09, "Digit8"),
    (0x0a, "Digit9"),
    (0x0b, "Digit0"),
    (0x0c, "Minus"),
    (0x0d, "Equal"),
    (0x0e, "Backspace"),
    (0x0f, "Tab"),
    (0x10, "KeyQ"),
    (0x11, "KeyW"),
    (0x12, "KeyE"),
    (0x13, "KeyR"),
    (0x14, "KeyT"),
    (0x15, "KeyY"),
    (0x16, "KeyU"),
    (0x17, "KeyI"),
    (0x18, "KeyO"),
    (0x19, "KeyP"),
    (0x1a, "BracketLeft"),
    (0x1b, "BracketRight"),
    (0x1c, "Enter"),
    (0x1d, "ControlLeft"),
    (0x1e, "KeyA"),
    (0x1f, "KeyS"),
    (0x20, "KeyD"),
    (0x21, "KeyF"),
    (0x22, "KeyG"),
    (0x23, "KeyH"),
    (0x24, "KeyJ"),
    (0x25, "KeyK"),
    (0x26, "KeyL"),
    (0x27, "Semicolon"),
    (0x28, "Quote"),
    (0x29, "Backquote"),
    (0x2a, "ShiftLeft"),
    (0x2b, "Backslash"),
    (0x2c, "KeyZ"),
    (0x2d, "KeyX"),
    (0x2e, "KeyC"),
    (0x2f, "KeyV"),
    (0x30, "KeyB"),
    (0x31, "KeyN"),
    (0x32, "KeyM"),
    (0x33, "Comma"),
    (0x34, "Period"),
    (0x35, "Slash"),
    (0x36, "ShiftRight"),
    (0x37, "NumpadMultiply"),
    (0x38, "AltLeft"),
    (0x39, "Space"),
    (0x3a, "CapsLock"),
    (0x3b, "F1"),
    (0x3c, "F2"),
    (0x3d, "F3"),
    (0x3e, "F4"),
    (0x3f, "F5"),
    (0x40, "F6"),
    (0x41, "F7"),
    (0x42, "F8"),
    (0x43, "F9"),
    (0x44, "F10"),
    (0x45, "NumLock"),
    (0x46, "ScrollLock"),
    (0x47, "Numpad7"),
    (0x48, "Numpad8"),
    (0x49, "Numpad9"),
    (0x4a, "NumpadSubtract"),
    (0x4b, "Numpad4"),
    (0x4c, "Numpad5"),
    (0x4d, "Numpad6"),
    (0x4e, "NumpadAdd"),
    (0x4f, "Numpad1"),
    (0x50, "Numpad2"),
    (0x51, "Numpad3"),
    (0x52, "Numpad0"),
    (0x53, "NumpadDecimal"),
    (0x56, "IntlBackslash"),
];

/// DOM `code` of keys sent with the extended prefix (`E0`).
const EXTENDED: [(u32, &str); 17] = [
    (0x1c, "NumpadEnter"),
    (0x1d, "ControlRight"),
    (0x35, "NumpadDivide"),
    (0x37, "PrintScreen"),
    (0x38, "AltRight"),
    (0x47, "Home"),
    (0x48, "ArrowUp"),
    (0x49, "PageUp"),
    (0x4b, "ArrowLeft"),
    (0x4d, "ArrowRight"),
    (0x4f, "End"),
    (0x50, "ArrowDown"),
    (0x51, "PageDown"),
    (0x52, "Insert"),
    (0x53, "Delete"),
    (0x5b, "MetaLeft"),
    (0x5c, "MetaRight"),
];

/// The DOM `code` of a key from its scan code and extended flag (bits 16–24 of a key message); F11 and F12 have
/// scan codes past the table's run.
pub fn dom_code(scan_code: u32, extended: bool) -> Option<&'static str> {
    if extended {
        if scan_code == 0x5d {
            return Some("ContextMenu");
        }
        return EXTENDED
            .iter()
            .find(|(scan, _)| *scan == scan_code)
            .map(|(_, code)| *code);
    }
    match scan_code {
        0x57 => Some("F11"),
        0x58 => Some("F12"),
        _ => PLAIN
            .iter()
            .find(|(scan, _)| *scan == scan_code)
            .map(|(_, code)| *code),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_map_to_dom_codes_with_the_extended_prefix_deciding_the_twins() {
        assert_eq!(dom_code(0x1e, false), Some("KeyA"));
        assert_eq!(dom_code(0x1c, false), Some("Enter"));
        assert_eq!(dom_code(0x1c, true), Some("NumpadEnter"));
        assert_eq!(dom_code(0x48, false), Some("Numpad8"));
        assert_eq!(dom_code(0x48, true), Some("ArrowUp"));
        assert_eq!(
            (dom_code(0x57, false), dom_code(0x5d, true)),
            (Some("F11"), Some("ContextMenu"))
        );
        assert_eq!(dom_code(0x7f, false), None);
    }

    #[test]
    fn a_wheel_notch_scrolls_a_hundred_pixels_the_dom_way() {
        assert!((wheel_pixels(120) + 100.0).abs() < f64::EPSILON);
        assert!((wheel_pixels(-240) - 200.0).abs() < f64::EPSILON);
    }
}
