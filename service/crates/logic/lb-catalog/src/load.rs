//! Catalogue files: `{"format": "lb-catalog/1", "kind": …, "records": […]}`.

use serde::{Deserialize, Serialize};

use crate::records::cards::GpuCardsRecord;
use crate::records::codecs::CodecSetRecord;
use crate::records::fonts::FontSetRecord;
use crate::records::gpu::GpuSetRecord;
use crate::records::hardware::HardwareStatsRecord;
use crate::records::keyboard::KeyboardLayoutRecord;
use crate::records::screens::ScreenSetRecord;
use crate::records::voices::VoiceSetRecord;

/// Format tag of catalogue files.
pub const FORMAT: &str = "lb-catalog/1";

/// One catalogue file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "records", rename_all = "snake_case")]
pub enum CatalogFile {
    /// `data/gpu_sets/`.
    GpuSets(Vec<GpuSetRecord>),
    /// `data/gpu_cards/`.
    GpuCards(Vec<GpuCardsRecord>),
    /// `data/font_sets/`.
    FontSets(Vec<FontSetRecord>),
    /// `data/voice_sets/`.
    VoiceSets(Vec<VoiceSetRecord>),
    /// `data/screens/`.
    Screens(Vec<ScreenSetRecord>),
    /// `data/codecs/`.
    Codecs(Vec<CodecSetRecord>),
    /// `data/keyboard_layouts/`.
    KeyboardLayouts(Vec<KeyboardLayoutRecord>),
    /// `data/hardware/`.
    Hardware(Vec<HardwareStatsRecord>),
}

/// Why the catalogue cannot be used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogError {
    /// The file or record.
    pub place: String,
    /// What is wrong.
    pub problem: String,
}

impl std::fmt::Display for CatalogError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.place, self.problem)
    }
}

impl std::error::Error for CatalogError {}

/// Reads one file's text.
pub fn parse(name: &str, text: &str) -> Result<CatalogFile, CatalogError> {
    let error = |problem: String| CatalogError {
        place: name.to_string(),
        problem,
    };
    let value: serde_json::Value = serde_json::from_str(text).map_err(|e| error(e.to_string()))?;
    if value.get("format").and_then(serde_json::Value::as_str) != Some(FORMAT) {
        return Err(error(format!("not {FORMAT}")));
    }
    let mut body = value;
    if let Some(object) = body.as_object_mut() {
        object.remove("format");
    }
    serde_json::from_value(body).map_err(|e| error(e.to_string()))
}
