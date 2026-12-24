//! The whole generation: request + seed → device model and the profile's seed.

use lb_api::methods::fingerprint::generate::{DeviceClass, FingerprintRequest};
use lb_catalog::Catalog;
use lb_platform::host::HostFacts;
use lb_profile_schema::device::os::OsName;
use lb_profile_schema::noise::Noise;
use lb_profile_schema::{Device, Seed};
use serde_json::{Value, json};

use crate::error::{GenerateError, GenerateResult};
use crate::random::Draws;
use crate::steps;

/// A generated model.
#[derive(Debug, Clone, PartialEq)]
pub struct Generated {
    /// The device model.
    pub device: Device,
    /// The profile's seed (the request's).
    pub noise: Noise,
    /// The display language the sets were chosen for.
    pub language: String,
}

/// A desktop or a laptop, among the classes the catalogue has GPU sets for.
fn choose_class(
    catalog: &Catalog,
    os: OsName,
    test_data: bool,
    host: Option<&HostFacts>,
    draws: &mut Draws,
) -> GenerateResult<DeviceClass> {
    let classes: Vec<DeviceClass> = [DeviceClass::Desktop, DeviceClass::Laptop]
        .into_iter()
        .filter(|class| steps::gpu::available(catalog, os, *class, test_data, host))
        .collect();
    let index = draws
        .weighted(&vec![1.0; classes.len()])
        .ok_or_else(|| crate::error::missing("GPU set", steps::os::key(os)))?;
    Ok(classes[index])
}

/// The parts that follow the class and the OS alone: audio, media devices, battery, touch, storage, theme and how
/// text is drawn.
fn class_parts(device: &mut Value, os: OsName, class: DeviceClass, seed: &Seed) {
    if let (Some(object), Some(rest)) = (
        device.as_object_mut(),
        steps::media::parts(class, &mut Draws::new(seed, "media")).as_object(),
    ) {
        object.extend(rest.clone());
    }
    if let Some(text) = steps::text::text_rendering(os, &mut Draws::new(seed, "text")) {
        device["text_rendering"] = text;
    }
}

/// Generates a model for `request` with `seed` (the request's own seed is ignored here: the caller resolves it).
/// With `host`, the claimed hardware stays within it (cores ≤ its cores, a GPU of its vendor — a page measures the
/// real ones). `test_data` lets records of origin `test` be chosen (tests only).
pub fn generate(
    request: &FingerprintRequest,
    seed: &Seed,
    catalog: &Catalog,
    test_data: bool,
    host: Option<&HostFacts>,
) -> GenerateResult<Generated> {
    let os = request.os.unwrap_or(OsName::Windows);
    let draws = |step: &str| Draws::new(seed, step);
    let class = match request.class {
        Some(class) => class,
        None => choose_class(catalog, os, test_data, host, &mut draws("class"))?,
    };
    let hardware = steps::hardware::hardware(
        catalog,
        os,
        &request.constraints,
        host,
        &mut draws("hardware"),
    )?;
    let gpu = steps::gpu::gpu(catalog, os, class, test_data, host, &mut draws("gpu"))?;
    let screen = steps::screen::screen(
        catalog,
        os,
        Some(class),
        request.constraints.screen.as_ref(),
        &mut draws("screen"),
    )?;
    let (screens, window) = steps::screen::parts(os, screen, class);
    let language = lb_locale::computer(request.country.as_ref()).display;
    let mut device = json!({
        "os": steps::os::os(os),
        "browser": {"brand": "chrome", "version": "engine"},
        "cpu": {"cores": hardware.cores},
        "memory_gb": hardware.memory_gb,
        "gpu": {"set": gpu.id.0, "version": gpu.version},
        "screens": screens,
        "window": window,
        "fonts": steps::sets::fonts(catalog, os, language)?,
        "voices": steps::sets::voices(catalog, os, language)?,
        "keyboard": "auto",
    });
    class_parts(&mut device, os, class, seed);
    if let Some(driver) =
        steps::graphics_driver::graphics_driver(gpu, &mut draws("graphics_driver"))
    {
        device["graphics_driver"] = driver;
    }
    let device: Device = serde_json::from_value(device)
        .map_err(|e| GenerateError(format!("the generated model is invalid: {e}")))?;
    let noise = steps::seeds::noise(seed);
    Ok(Generated {
        device,
        noise,
        language: language.to_string(),
    })
}
