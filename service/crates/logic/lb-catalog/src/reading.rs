//! A GPU set the service read on the computer it runs on (ADR 0017): most computers have a card nobody recorded for the
//! catalogue, and what a page may be told of a card is what the real one says. The page script is
//! `tools/collector/gpu.js`.

use lb_profile_schema::catalog_ref::SetId;
use lb_profile_schema::device::os::OsName;
use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::check;
use crate::collected::{CollectedWebGl, without_experiments};
use crate::load::CatalogError;
use crate::names::{gpu_name, id_name};
use crate::records::gpu::{GpuSetRecord, WebGpuView};
use crate::records::{Origin, Source};

/// What the ids of sets read on a computer begin with.
pub const PREFIX: &str = "this-computer/";

/// Names of what draws where there is no card (or no driver of it).
const SOFTWARE: [&str; 3] = ["SwiftShader", "Microsoft Basic Render", "WARP"];

/// What the page script answers.
#[derive(Debug, Clone, Deserialize)]
pub struct GpuReading {
    /// WebGL; absent when the browser draws none.
    pub webgl: Option<CollectedWebGl>,
    /// WebGPU; absent when there is no adapter for it.
    #[serde(default)]
    pub webgpu: Option<WebGpuView>,
}

/// What the page cannot tell.
#[derive(Debug, Clone)]
pub struct Computer {
    /// Its OS.
    pub os: OsName,
    /// `desktop` or `laptop`.
    pub class: String,
    /// Display adapters with their dedicated memory, as the OS names them.
    pub adapters: Vec<(String, Option<u32>)>,
    /// Version of the browser that read.
    pub browser: String,
    /// `YYYY-MM-DD`.
    pub read_on: String,
}

fn refused(problem: String) -> CatalogError {
    CatalogError {
        place: "this computer's graphics card".into(),
        problem,
    }
}

/// Eight digits of the values: two computers with different ones never share an id, wherever a profile moves.
fn mark(set: &GpuSetRecord) -> String {
    let values = serde_json::json!([
        set.os,
        set.classes,
        set.unmasked_vendor,
        set.unmasked_renderer,
        set.vram_mb,
        set.webgl,
        set.webgl2,
        set.webgpu
    ]);
    let digest = Sha256::digest(values.to_string().as_bytes());
    digest.iter().take(4).map(|b| format!("{b:02x}")).collect()
}

/// Chrome's major version in a whole one.
pub fn major(version: &str) -> Option<&str> {
    version.split('.').next().filter(|major| !major.is_empty())
}

/// The set of what was read. Software that draws in place of a card is refused: a profile must not claim it.
pub fn record(reading: GpuReading, computer: &Computer) -> Result<GpuSetRecord, CatalogError> {
    let webgl = reading
        .webgl
        .ok_or_else(|| refused("the browser draws no WebGL on it".into()))?;
    let renderer = &webgl.unmasked_renderer;
    if renderer.is_empty() || SOFTWARE.iter().any(|name| renderer.contains(name)) {
        return Err(refused(format!("software draws in its place ({renderer})")));
    }
    let name = gpu_name(renderer);
    let memory = |(adapter, memory): &(String, Option<u32>)| (*adapter == name).then_some(*memory);
    let backend = if renderer.contains("Metal") {
        "metal"
    } else {
        "d3d11"
    };
    let mut set = GpuSetRecord {
        id: SetId(String::new()),
        version: 1,
        source: Source {
            origin: Origin::ThisComputer,
            reference: format!("{name}, read by the engine {}", computer.browser),
            collected_at: computer.read_on.clone(),
        },
        read_with: major(&computer.browser)
            .map(Into::into)
            .into_iter()
            .collect(),
        os: computer.os,
        backend: backend.into(),
        classes: vec![computer.class.clone()],
        vram_mb: computer.adapters.iter().find_map(memory).flatten(),
        unmasked_vendor: webgl.unmasked_vendor,
        unmasked_renderer: webgl.unmasked_renderer,
        webgl: webgl.webgl,
        webgl2: webgl.webgl2,
        webgpu: reading.webgpu.map(without_experiments),
    };
    set.id.0 = format!("{PREFIX}{}-{}", id_name(&name), mark(&set));
    check::gpu_set(&set)?;
    Ok(set)
}

/// Whether a page reads the same of both, whatever they are called.
pub fn same_values(one: &GpuSetRecord, other: &GpuSetRecord) -> bool {
    one.os == other.os
        && one.unmasked_vendor == other.unmasked_vendor
        && one.unmasked_renderer == other.unmasked_renderer
        && same_limits(one, other)
}

/// Whether both have the same limits, extensions and features: two cards of one architecture, or one card twice.
pub fn same_limits(one: &GpuSetRecord, other: &GpuSetRecord) -> bool {
    one.webgl == other.webgl && one.webgl2 == other.webgl2 && one.webgpu == other.webgpu
}
