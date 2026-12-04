//! Catalogue records from a collector result (`lb-collector/1`, `tools/collector/`): the GPU set, the voice set, the
//! codec set and the keyboard layout of the device it ran on.

use std::collections::BTreeMap;

use lb_profile_schema::catalog_ref::SetId;
use lb_profile_schema::device::os::OsName;
use serde::Deserialize;
use serde_json::Value;

use crate::load::CatalogError;
use crate::records::codecs::CodecSetRecord;
use crate::records::gpu::{GpuSetRecord, WebGlView, WebGpuView};
use crate::records::keyboard::KeyboardLayoutRecord;
use crate::records::voices::{Voice, VoiceSetRecord};
use crate::records::{Origin, Source};

/// The parts of a collector result the catalogue takes.
#[derive(Debug, Clone, Deserialize)]
pub struct Collected {
    /// `lb-collector/1`.
    pub format: String,
    /// `YYYY-MM-DD`.
    pub collected_at: String,
    /// WebGL.
    pub webgl: CollectedWebGl,
    /// WebGPU, when the browser exposed it.
    #[serde(default)]
    pub webgpu: Option<WebGpuView>,
    /// Voices.
    #[serde(default)]
    pub voices: Vec<Voice>,
    /// Codecs.
    pub codecs: CollectedCodecs,
    /// `getLayoutMap()`.
    #[serde(default)]
    pub keyboard: Option<BTreeMap<String, String>>,
}

/// WebGL of a collector result.
#[derive(Debug, Clone, Deserialize)]
pub struct CollectedWebGl {
    /// `UNMASKED_VENDOR_WEBGL`.
    pub unmasked_vendor: String,
    /// `UNMASKED_RENDERER_WEBGL`.
    pub unmasked_renderer: String,
    /// WebGL 1.
    pub webgl: WebGlView,
    /// WebGL 2.
    pub webgl2: WebGlView,
}

/// Codecs of a collector result.
#[derive(Debug, Clone, Deserialize)]
pub struct CollectedCodecs {
    /// `canPlayType`.
    pub can_play_type: BTreeMap<String, String>,
    /// `MediaSource.isTypeSupported`.
    pub media_source: BTreeMap<String, bool>,
}

/// Where a collector result comes from.
#[derive(Debug, Clone)]
pub struct Device {
    /// OS.
    pub os: OsName,
    /// Catalogue prefix of the OS version (`windows-11`).
    pub os_prefix: String,
    /// Device classes the GPU is plausible for.
    pub classes: Vec<String>,
    /// A description of the device (no personal data).
    pub reference: String,
}

/// The records of one collector result.
#[derive(Debug, Clone, PartialEq)]
pub struct Records {
    /// GPU set.
    pub gpu: GpuSetRecord,
    /// Voice set, when the browser listed voices.
    pub voices: Option<VoiceSetRecord>,
    /// Codec set.
    pub codecs: CodecSetRecord,
    /// Keyboard layout, when the browser answered.
    pub keyboard: Option<KeyboardLayoutRecord>,
}

fn slug(text: &str) -> String {
    let lowered: String = text
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    lowered
        .split('-')
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

/// The GPU name of an ANGLE renderer string: `ANGLE (NVIDIA, NVIDIA GeForce GTX 1660 (0x00002184) Direct3D11 …)`
/// → `NVIDIA GeForce GTX 1660`; Metal: `ANGLE Metal Renderer: Apple M3` → `Apple M3`.
pub fn gpu_name(renderer: &str) -> String {
    let inner = renderer
        .strip_prefix("ANGLE (")
        .and_then(|r| r.split_once(", "))
        .map_or(renderer, |(_, rest)| rest);
    let inner = inner.split_once(" (0x").map_or(inner, |(name, _)| name);
    let inner = inner
        .strip_prefix("ANGLE Metal Renderer: ")
        .unwrap_or(inner);
    inner
        .split(" Direct3D")
        .next()
        .unwrap_or(inner)
        .split(", Unspecified")
        .next()
        .unwrap_or(inner)
        .trim()
        .to_string()
}

/// The vendor of an ANGLE renderer string (`ANGLE (NVIDIA, …)` → `nvidia`) or an adapter (`Intel(R) UHD` → `intel`).
pub fn gpu_vendor(name: &str) -> String {
    let inner = name
        .strip_prefix("ANGLE (")
        .map_or(name, |rest| rest.split(',').next().unwrap_or(rest));
    let first = inner.split_whitespace().next().unwrap_or_default();
    first
        .chars()
        .take_while(char::is_ascii_alphabetic)
        .collect::<String>()
        .to_lowercase()
}

/// The layout a `getLayoutMap()` answer belongs to, by the letters of the first row.
pub fn layout_name(keys: &BTreeMap<String, String>) -> String {
    let key = |code: &str| keys.get(code).map(String::as_str).unwrap_or_default();
    match (key("KeyQ"), key("KeyW"), key("KeyY")) {
        ("q", "w", "y") => "en-US".into(),
        ("q", "w", "z") => "de-DE".into(),
        ("a", "z", "y") => "fr-FR".into(),
        ("й", "ц", "н") => "ru-RU".into(),
        ("й", "ц", _) => "uk-UA".into(),
        (q, w, y) => format!("other-{}", slug(&format!("{q}{w}{y}"))),
    }
}

fn gpu_record(collected: &Collected, device: &Device, source: &Source) -> GpuSetRecord {
    let name = gpu_name(&collected.webgl.unmasked_renderer);
    let backend = if collected.webgl.unmasked_renderer.contains("Metal") {
        "metal"
    } else {
        "d3d11"
    };
    let os_part = device
        .os_prefix
        .replace("windows-", "win")
        .replace("macos-", "macos");
    GpuSetRecord {
        id: SetId(format!("{}-{backend}-{os_part}", slug(&name))),
        version: 1,
        source: source.clone(),
        os: device.os,
        backend: backend.into(),
        classes: device.classes.clone(),
        unmasked_vendor: collected.webgl.unmasked_vendor.clone(),
        unmasked_renderer: collected.webgl.unmasked_renderer.clone(),
        webgl: collected.webgl.webgl.clone(),
        webgl2: collected.webgl.webgl2.clone(),
        webgpu: collected.webgpu.clone(),
    }
}

fn voice_record(collected: &Collected, device: &Device, source: &Source) -> Option<VoiceSetRecord> {
    let default = collected
        .voices
        .iter()
        .find(|v| v.default)
        .or(collected.voices.first())?;
    Some(VoiceSetRecord {
        id: SetId(format!("{}/{}", device.os_prefix, default.lang)),
        version: 1,
        source: source.clone(),
        os: device.os,
        voices: collected.voices.clone(),
    })
}

fn codec_record(collected: &Collected, device: &Device, source: &Source) -> CodecSetRecord {
    let name = gpu_name(&collected.webgl.unmasked_renderer);
    let vendor = slug(name.split_whitespace().next().unwrap_or("gpu"));
    CodecSetRecord {
        id: SetId(format!("{}/{vendor}", device.os_prefix)),
        version: 1,
        source: source.clone(),
        os: device.os,
        can_play_type: collected.codecs.can_play_type.clone(),
        media_source: collected.codecs.media_source.clone(),
    }
}

fn keyboard_record(
    collected: &Collected,
    device: &Device,
    source: &Source,
) -> Option<KeyboardLayoutRecord> {
    let keys = collected.keyboard.as_ref()?;
    Some(KeyboardLayoutRecord {
        id: SetId(format!("{}/{}", os_key(device.os), layout_name(keys))),
        version: 1,
        source: source.clone(),
        keys: keys.clone(),
    })
}

/// Reads a collector result and turns it into catalogue records.
pub fn records(text: &str, device: &Device) -> Result<Records, CatalogError> {
    let error = |problem: String| CatalogError {
        place: "collector result".into(),
        problem,
    };
    let value: Value = serde_json::from_str(text).map_err(|e| error(e.to_string()))?;
    let collected: Collected = serde_json::from_value(value).map_err(|e| error(e.to_string()))?;
    if collected.format != "lb-collector/1" {
        return Err(error(format!(
            "format {} is not lb-collector/1",
            collected.format
        )));
    }
    let source = Source {
        origin: Origin::OwnerDevice,
        reference: device.reference.clone(),
        collected_at: collected.collected_at.clone(),
    };
    Ok(Records {
        gpu: gpu_record(&collected, device, &source),
        voices: voice_record(&collected, device, &source),
        codecs: codec_record(&collected, device, &source),
        keyboard: keyboard_record(&collected, device, &source),
    })
}

/// `windows` / `macos`.
pub fn os_key(os: OsName) -> &'static str {
    match os {
        OsName::Windows => "windows",
        OsName::Macos => "macos",
    }
}
