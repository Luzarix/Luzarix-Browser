//! The catalogue built into the crate: every file of `data/`, checked when first used.

use std::sync::OnceLock;

use crate::catalog::Catalog;
use crate::load::CatalogError;

/// The files of `data/`, by path (`font_sets/windows-11.json`).
pub const FILES: &[(&str, &str)] = &[
    (
        "codecs/reference-devices.json",
        include_str!("../data/codecs/reference-devices.json"),
    ),
    (
        "font_sets/windows-10.json",
        include_str!("../data/font_sets/windows-10.json"),
    ),
    (
        "font_sets/windows-11.json",
        include_str!("../data/font_sets/windows-11.json"),
    ),
    (
        "gpu_cards/amd.json",
        include_str!("../data/gpu_cards/amd.json"),
    ),
    (
        "gpu_cards/intel.json",
        include_str!("../data/gpu_cards/intel.json"),
    ),
    (
        "gpu_cards/nvidia.json",
        include_str!("../data/gpu_cards/nvidia.json"),
    ),
    (
        "gpu_sets/reference-devices.json",
        include_str!("../data/gpu_sets/reference-devices.json"),
    ),
    (
        "hardware/apify-fingerprint-suite.json",
        include_str!("../data/hardware/apify-fingerprint-suite.json"),
    ),
    (
        "keyboard_layouts/windows.json",
        include_str!("../data/keyboard_layouts/windows.json"),
    ),
    (
        "screens/apify-fingerprint-suite.json",
        include_str!("../data/screens/apify-fingerprint-suite.json"),
    ),
    (
        "voice_sets/reference-devices.json",
        include_str!("../data/voice_sets/reference-devices.json"),
    ),
    (
        "voice_sets/windows-languages.json",
        include_str!("../data/voice_sets/windows-languages.json"),
    ),
];

/// The built-in catalogue.
pub fn catalog() -> Result<&'static Catalog, CatalogError> {
    static CATALOG: OnceLock<Result<Catalog, CatalogError>> = OnceLock::new();
    CATALOG
        .get_or_init(|| Catalog::from_files(FILES.iter().copied()))
        .as_ref()
        .map_err(Clone::clone)
}
