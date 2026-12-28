//! "Like this computer": the model takes this computer's real values (plan §5.3) — OS build, cores, memory, screens
//! from the OS, the GPU set of its card (read by the service, ADR 0017, or the catalogue's for its adapter), font and
//! voice sets of its language. Only the seed is the profile's own: two such profiles draw alike, as two browsers of
//! one PC.

use lb_api::methods::fingerprint::generate::DeviceClass;
use lb_catalog::Catalog;
use lb_catalog::collected::gpu_name;
use lb_catalog::host_gpu::no_card;
use lb_platform::host::{HostFacts, HostGpu};
use lb_profile_schema::device::os::OsName;
use lb_profile_schema::{Device, Seed};
use serde_json::{Value, json};

use crate::error::{GenerateError, GenerateResult};
use crate::generate::Generated;
use crate::random::Draws;
use crate::steps;
use crate::steps::monitor::Showing;

fn gpu_set<'a>(
    catalog: &'a Catalog,
    os: OsName,
    adapters: &[HostGpu],
) -> GenerateResult<&'a lb_catalog::records::gpu::GpuSetRecord> {
    if let Some(own) = catalog.own_gpu() {
        return Ok(own);
    }
    let wanted: Vec<String> = adapters.iter().map(|a| a.name.to_lowercase()).collect();
    catalog
        .gpu_sets
        .iter()
        .filter(|g| g.os == os)
        .find(|g| {
            wanted
                .iter()
                .any(|a| a == &gpu_name(&g.unmasked_renderer).to_lowercase())
        })
        .ok_or_else(|| {
            let named: Vec<_> = adapters.iter().map(|a| (a.name.as_str(), None)).collect();
            if no_card(&named) {
                return GenerateError("this computer has no graphics card".into());
            }
            let adapter = named.first().map_or("this computer's GPU", |(name, _)| name);
            GenerateError(format!(
                "nothing is known of {adapter} yet: the service reads it once an engine is installed"
            ))
        })
}

fn screens(facts: &HostFacts) -> Value {
    let list: Vec<Value> = facts
        .screens
        .iter()
        .map(|s| {
            json!({"width": s.width, "height": s.height, "left": s.left, "top": s.top, "avail_width": s.avail_width,
                "avail_height": s.avail_height, "avail_left": s.avail_left, "avail_top": s.avail_top, "dpr": s.dpr,
                "color_depth": 24, "refresh_hz": 60, "gamut": "srgb"})
        })
        .collect();
    Value::Array(list)
}

/// The model of this computer.
pub fn like_host(facts: &HostFacts, catalog: &Catalog, seed: &Seed) -> GenerateResult<Generated> {
    if facts.os != "windows" {
        return Err(GenerateError(
            "\"like this computer\" works on Windows for now (macOS: stage E)".into(),
        ));
    }
    let os = OsName::Windows;
    let primary = facts
        .screens
        .first()
        .ok_or_else(|| GenerateError("the OS reports no screen".into()))?;
    let gpu = gpu_set(catalog, os, &facts.gpus)?;
    let language = facts.languages.first().map_or("en-US", String::as_str);
    let version = facts.os_version.clone().unwrap_or_else(|| "11".into());
    let mut device = json!({
        "os": {"name": "windows", "version": version, "build": facts.os_build.clone().unwrap_or_else(|| "26200".into()),
            "arch": "x86_64", "bitness": 64},
        "browser": {"brand": "chrome", "version": "engine"},
        "cpu": {"cores": facts.cores.max(1)},
        "memory_gb": facts.memory_gb.max(1),
        "gpu": {"set": gpu.id.0, "version": gpu.version},
        "screens": screens(facts),
        "window": {"width": primary.avail_width, "height": primary.avail_height, "x": primary.avail_left - primary.left,
            "y": primary.avail_top - primary.top, "frame": if version == "10" { "windows-10" } else { "windows-11" }, "maximized": true},
        "fonts": steps::sets::fonts(catalog, os, language)?,
        "voices": steps::sets::voices(catalog, os, language)?,
        "keyboard": "auto",
    });
    let class = if facts.portable {
        DeviceClass::Laptop
    } else {
        DeviceClass::Desktop
    };
    if let (Some(object), Some(rest)) = (
        device.as_object_mut(),
        steps::media::parts(class, &mut Draws::new(seed, "media")).as_object(),
    ) {
        object.extend(rest.clone());
    }
    let device: Device = serde_json::from_value(device)
        .map_err(|e| GenerateError(format!("the host model is invalid: {e}")))?;
    Ok(Generated {
        device,
        noise: steps::seeds::noise(seed),
        language: language.to_string(),
        showing: Showing::Whole,
    })
}
