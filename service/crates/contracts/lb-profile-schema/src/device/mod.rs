//! The device model: one coherent description of the computer a profile presents. The engine computes every
//! fingerprint surface from it; no surface value can be set around it.

pub mod audio;
pub mod battery;
pub mod browser;
pub mod cpu;
pub mod fonts;
pub mod gpu;
pub mod graphics_driver;
pub mod keyboard;
pub mod look;
pub mod media_devices;
pub mod memory;
pub mod os;
pub mod screens;
pub mod storage;
pub mod text_rendering;
pub mod theme;
pub mod touch;
pub mod voices;
pub mod window;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::auto_value::AutoOr;
use audio::Audio;
use battery::Battery;
use browser::Browser;
use cpu::Cpu;
use fonts::{FontFamily, FontSet};
use gpu::GpuSet;
use graphics_driver::GraphicsDriver;
use keyboard::KeyboardLayout;
use media_devices::MediaDevices;
use memory::MemoryGb;
use os::Os;
use screens::Screen;
use storage::StorageGb;
use text_rendering::TextRendering;
use theme::Theme;
use touch::TouchPoints;
use voices::VoiceSet;
use window::Window;

/// The device a profile presents to sites.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Device {
    /// Operating system.
    pub os: Os,
    /// Browser brand and version.
    #[serde(default)]
    pub browser: Browser,
    /// Processor.
    pub cpu: Cpu,
    /// Installed memory in GB (the engine rounds it the way `navigator.deviceMemory` does).
    pub memory_gb: MemoryGb,
    /// Graphics adapter: a catalogue set with every WebGL and WebGPU value.
    pub gpu: GpuSet,
    /// Displays; the first one is the primary display.
    #[schemars(length(min = 1, max = 4))]
    pub screens: Vec<Screen>,
    /// Browser window; absent means "fill the available area of the primary display".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub window: Option<Window>,
    /// Audio output.
    #[serde(default)]
    pub audio: Audio,
    /// Number of media devices of each kind.
    #[serde(default)]
    pub media_devices: MediaDevices,
    /// Installed fonts: a catalogue set of the OS and its language packs.
    pub fonts: FontSet,
    /// Font families the user imported from their own licensed system, added to the set.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[schemars(length(max = 256))]
    pub user_fonts: Vec<FontFamily>,
    /// Speech synthesis voices: a catalogue set of the OS and language.
    pub voices: VoiceSet,
    /// Keyboard layout; `"auto"` follows the first language.
    #[serde(default)]
    pub keyboard: AutoOr<KeyboardLayout>,
    /// Touch points (`navigator.maxTouchPoints`); 0 for a device without a touch screen.
    #[serde(default)]
    pub touch_points: TouchPoints,
    /// Battery; `"none"` for a desktop computer.
    #[serde(default)]
    pub battery: Battery,
    /// Disk size in GB (the storage quota follows from it).
    pub storage_gb: StorageGb,
    /// Colour scheme and accessibility preferences.
    #[serde(default)]
    pub theme: Theme,
    /// How the system draws text (Windows; ADR 0010); absent: as the host draws it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text_rendering: Option<TextRendering>,
    /// What the user set in the graphics driver's control panel (ADR 0012); absent: the driver's defaults.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub graphics_driver: Option<GraphicsDriver>,
}
