//! Browser window.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The browser window: outer size and position in CSS pixels (`outerWidth`, `outerHeight`, `screenX`, `screenY`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Window {
    /// Outer width.
    #[schemars(range(min = 320, max = 16384))]
    pub width: u32,
    /// Outer height.
    #[schemars(range(min = 240, max = 16384))]
    pub height: u32,
    /// Left edge in the virtual desktop.
    #[serde(default)]
    pub x: i32,
    /// Top edge in the virtual desktop.
    #[serde(default)]
    pub y: i32,
    /// Window frame style, which decides the difference between outer and inner sizes.
    pub frame: WindowFrame,
    /// Maximised window: fills the available area of its display.
    #[serde(default)]
    pub maximized: bool,
}

/// Window frame style.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum WindowFrame {
    /// Windows 10.
    #[serde(rename = "windows-10")]
    Windows10,
    /// Windows 11.
    #[serde(rename = "windows-11")]
    Windows11,
    /// macOS.
    #[serde(rename = "macos")]
    Macos,
}
