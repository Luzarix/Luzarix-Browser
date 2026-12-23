//! Input events. They reach the page as native input of the window: trusted, with full event sequences.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A mouse button.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum MouseButton {
    #[default]
    Left,
    Right,
    Middle,
    Back,
    Forward,
}

/// A modifier key held during an event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum Modifier {
    Alt,
    AltGraph,
    Control,
    Meta,
    Shift,
}

/// What a mouse event does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum MouseAction {
    /// Move to the point.
    Move,
    /// Press the button.
    Down,
    /// Release the button.
    Up,
    /// Move, press and release (`click_count` times).
    Click,
}

/// A mouse event.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MouseEvent {
    /// What it does.
    pub action: MouseAction,
    /// Viewport x in CSS pixels.
    pub x: f64,
    /// Viewport y in CSS pixels.
    pub y: f64,
    /// Button of `down`, `up` and `click`.
    #[serde(default)]
    pub button: MouseButton,
    /// 2 for a double click.
    #[serde(default = "one")]
    #[schemars(range(min = 1, max = 3))]
    pub click_count: u8,
    /// Held modifiers.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub modifiers: Vec<Modifier>,
}

/// What a key event does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum KeyAction {
    /// Press.
    Down,
    /// Release.
    Up,
    /// Press and release.
    Press,
}

/// A key event. With `code` the profile's keyboard layout decides `key`; with `key` only, the layout finds the code.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct KeyEvent {
    /// What it does.
    pub action: KeyAction,
    /// Physical key (`KeyA`, `Enter`, `ArrowLeft`), on the profile's layout.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// Key value (`a`, `Enter`): the key that gives it is found by the layout, or by the US one; with `code`, it says
    /// what that key gives.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// Held modifiers.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub modifiers: Vec<Modifier>,
    /// What an input method (Japanese, Chinese, Korean) makes of the key.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ime: Option<ImeStep>,
}

/// What an input method makes of a key press. The page sees the key as `Process`, as Windows gives it to Chrome.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ImeStep {
    /// Text the press commits, in place of the composition.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commit: Option<String>,
    /// The composition after the press.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub composition: Option<String>,
    /// The page gets the key itself too, as the space after a Korean word.
    #[serde(default)]
    pub passes: bool,
}

/// Unit of wheel deltas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum DeltaMode {
    #[default]
    Pixel,
    Line,
    Page,
}

/// A wheel event.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WheelEvent {
    /// Viewport x.
    pub x: f64,
    /// Viewport y.
    pub y: f64,
    /// Horizontal delta.
    #[serde(default)]
    pub delta_x: f64,
    /// Vertical delta.
    #[serde(default)]
    pub delta_y: f64,
    /// Unit of the deltas.
    #[serde(default)]
    pub delta_mode: DeltaMode,
    /// Held modifiers.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub modifiers: Vec<Modifier>,
}

/// What a touch event does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum TouchAction {
    Start,
    Move,
    End,
    Cancel,
}

/// One touch point or pen contact.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TouchPoint {
    /// Identifier of the contact while it lasts.
    pub id: u32,
    /// Viewport x.
    pub x: f64,
    /// Viewport y.
    pub y: f64,
    /// Contact radius in CSS pixels.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radius: Option<f64>,
    /// Pressure 0–1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(range(min = 0.0, max = 1.0))]
    pub force: Option<f64>,
    /// Pen tilt in degrees (x, y); a contact with tilt is a pen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tilt: Option<[f64; 2]>,
}

/// A touch event.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TouchEvent {
    /// What it does.
    pub action: TouchAction,
    /// Contacts of the event.
    #[schemars(length(min = 1, max = 10))]
    pub points: Vec<TouchPoint>,
}

/// Committed text (IME commit: any language).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TextEvent {
    /// The text.
    #[schemars(length(min = 1, max = 65536))]
    pub text: String,
}

/// Any input event of a schedule.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum InputEvent {
    Mouse(MouseEvent),
    Key(KeyEvent),
    Wheel(WheelEvent),
    Touch(TouchEvent),
    Text(TextEvent),
}

fn one() -> u8 {
    1
}
