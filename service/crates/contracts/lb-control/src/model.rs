//! The device model as the engine receives it: the profile's model with every `"auto"` resolved and every catalogue
//! set expanded. The engine computes every surface from this and from nothing else.

use std::net::IpAddr;

use lb_profile_schema::Device;
use lb_profile_schema::behavior::Behavior;
use lb_profile_schema::device::fonts::FontFamily;
use lb_profile_schema::device::keyboard::KeyboardLayout;
use lb_profile_schema::diagnostics::Surface;
use lb_profile_schema::geolocation::Coordinates;
use lb_profile_schema::locale::{LanguageList, TimeZoneName};
use lb_profile_schema::noise::Noise;
use lb_profile_schema::resolved::WebRtcEffective;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The resolved device model of a context.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EngineModel {
    /// The device section of the profile (`lbp/1`).
    pub device: Device,
    /// The GPU set of `device.gpu`, expanded: a document of the device catalogue.
    pub gpu: CatalogDocument,
    /// Font families: the font set of `device.fonts` plus `device.user_fonts`.
    pub fonts: Vec<FontFamily>,
    /// The voice set of `device.voices`, expanded: a document of the device catalogue.
    pub voices: CatalogDocument,
    /// Languages in effect.
    pub languages: LanguageList,
    /// Time zone in effect.
    pub timezone: TimeZoneName,
    /// Position in effect; absent when geolocation is blocked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub geolocation: Option<Coordinates>,
    /// Keyboard layout in effect.
    pub keyboard: KeyboardLayout,
    /// What its keys type: a document of the device catalogue. Absent for a layout the catalogue does not know, which
    /// then types as the US one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keyboard_keys: Option<CatalogDocument>,
    /// The profile's seed.
    pub noise: Noise,
    /// Input behaviour.
    pub behavior: Behavior,
    /// WebRTC mode in effect.
    pub webrtc: WebRtcEffective,
    /// Public IPs WebRTC reports (the proxy's exit).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub public_ips: Vec<IpAddr>,
    /// QUIC on.
    pub quic: bool,
    /// Surfaces left native (diagnostics only).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub disabled_surfaces: Vec<Surface>,
}

impl EngineModel {
    /// The anisotropic filtering the graphics driver forces, for [`crate::ENV_ANISOTROPIC_FILTERING`] of the host that
    /// opens this model; `None`: the driver's default. With WebGL left native the host's own driver decides.
    pub fn host_anisotropy(&self) -> Option<u32> {
        let native = self.disabled_surfaces.contains(&Surface::Webgl);
        let driver = self.device.graphics_driver.filter(|_| !native)?;
        Some(driver.anisotropic_filtering.samples())
    }

    /// The scale of a host whose windows are on the desktop: that of the model's screen, whatever the monitor's is.
    /// `None` for a model of several screens (one made after this computer), whose monitors keep their own, and where
    /// pages are to see the real screen.
    pub fn window_scale(&self) -> Option<f64> {
        let native = self.disabled_surfaces.contains(&Surface::Screen);
        match self.device.screens.as_slice() {
            [screen] if !native => Some(screen.dpr),
            _ => None,
        }
    }
}

/// A document of the device catalogue (a GPU or voice set, a keyboard layout). Its format belongs to the catalogue; `lbc/1` carries
/// it unchanged.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct CatalogDocument(pub serde_json::Value);
