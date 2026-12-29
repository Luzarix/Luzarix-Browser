//! `fingerprint.generate`.

use lb_profile_schema::device::os::OsName;
use lb_profile_schema::locale::CountryCode;
use lb_profile_schema::network::ProxyId;
use lb_profile_schema::noise::Noise;
use lb_profile_schema::{Device, Seed, ValidationReport};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::common::geometry::Size;

lb_rpc::method!(
    /// Generates a plausible device model and its seed; the same request with the same seed gives the same
    /// model. The validator's report comes with it.
    FingerprintGenerate, "fingerprint.generate", FingerprintRequest => GeneratedFingerprint
);

/// What to generate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[derive(Default)]
pub struct FingerprintRequest {
    /// Target OS; absent means the OS of this computer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub os: Option<OsName>,
    /// Take this computer's real values; such profiles look like one computer to a site.
    #[serde(default)]
    pub like_host: bool,
    /// Country the device should fit (usually the proxy's exit country).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country: Option<CountryCode>,
    /// Desktop or laptop.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub class: Option<DeviceClass>,
    /// Seed of the generator, kept as the profile's seed; random when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seed: Option<Seed>,
    /// The proxy the profile will use (absent: none): sites take computers with as many processors for one when they
    /// come from one address, so another number is drawn than the profiles behind this proxy have. `profiles.create`
    /// and `profiles.clone` know the profile's own proxy and ignore this one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proxy: Option<ProxyId>,
    /// The profile will go through the Tor network, where it shares its address with none of the others.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub tor: bool,
    /// Values the result must have.
    #[serde(default)]
    pub constraints: Constraints,
}

/// Kind of computer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum DeviceClass {
    /// A desktop computer (no battery).
    Desktop,
    /// A laptop (battery, built-in display).
    Laptop,
}

/// Values a generated model must have.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[derive(Default)]
pub struct Constraints {
    /// Logical cores.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cores: Option<u16>,
    /// Memory in GB.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memory_gb: Option<u16>,
    /// Size of the primary display in CSS pixels.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub screen: Option<Size>,
    /// GPU vendor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gpu_vendor: Option<GpuVendor>,
}

/// GPU vendor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum GpuVendor {
    Nvidia,
    Amd,
    Intel,
    Apple,
}

/// Result of `fingerprint.generate`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GeneratedFingerprint {
    /// The model.
    pub device: Device,
    /// The profile's seed.
    pub noise: Noise,
    /// The validator's report of the model.
    pub report: ValidationReport,
}
