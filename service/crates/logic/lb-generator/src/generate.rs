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
use crate::steps::gpu::Choice;
use crate::steps::monitor::Showing;

/// A generated model.
#[derive(Debug, Clone, PartialEq)]
pub struct Generated {
    /// The device model.
    pub device: Device,
    /// The profile's seed (the request's).
    pub noise: Noise,
    /// The display language the sets were chosen for.
    pub language: String,
    /// How this computer's monitor shows its screen (ADR 0022).
    pub showing: Showing,
}

const CLASSES: [DeviceClass; 2] = [DeviceClass::Desktop, DeviceClass::Laptop];

/// The kinds of computers a model can be of on `host` with no other wish than the OS.
pub fn classes(catalog: &Catalog, os: OsName, host: Option<&HostFacts>) -> Vec<DeviceClass> {
    let from = Choice {
        catalog,
        os,
        test_data: false,
        host,
        most_cores: steps::hardware::most_cores(&Default::default(), host),
    };
    let possible = |class: &DeviceClass| steps::gpu::class_weight(&from, *class) > 0.0;
    CLASSES.into_iter().filter(possible).collect()
}

/// A desktop or a laptop, as common as the GPUs the catalogue has for each.
fn choose_class(from: &Choice<'_>, draws: &mut Draws) -> GenerateResult<DeviceClass> {
    let weights = CLASSES.map(|class| steps::gpu::class_weight(from, class));
    let index = draws
        .weighted(&weights)
        .ok_or_else(|| steps::gpu::unread(from.os))?;
    Ok(CLASSES[index])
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

/// The parts one computer is sold with: the card, and the processors, memory and screen that go with it. And how
/// this computer's monitor shows the screen.
fn sold_parts(
    request: &FingerprintRequest,
    seed: &Seed,
    from: &Choice<'_>,
    class: DeviceClass,
) -> GenerateResult<(Value, Showing)> {
    let draws = |step: &str| Draws::new(seed, step);
    let gpu = steps::gpu::gpu(from, class, &mut draws("gpu"))?;
    let sold = steps::gpu::sold(from, gpu);
    let sold = sold.as_ref();
    let hardware = steps::hardware::hardware(
        from,
        class,
        &request.constraints,
        (gpu, sold),
        &mut draws("hardware"),
    )?;
    let drawn = steps::screen::screen(
        from,
        class,
        request.constraints.screen.as_ref(),
        sold,
        &mut draws("screen"),
    )?;
    let (screens, window) = steps::screen::parts(from.os, &drawn, class, &mut draws("window"));
    let mut parts = json!({
        "cpu": {"cores": hardware.cores},
        "memory_gb": hardware.memory_gb,
        "gpu": {"set": gpu.id.0, "version": gpu.version},
        "screens": screens,
        "window": window,
    });
    if let Some(driver) =
        steps::graphics_driver::graphics_driver(gpu, &mut draws("graphics_driver"))
    {
        parts["graphics_driver"] = driver;
    }
    Ok((parts, drawn.showing))
}

/// Generates a model for `request` with `seed` (the request's own seed is ignored here: the caller resolves it).
/// With `host`, the claimed hardware stays within it (cores ≤ its cores, a GPU of its vendor — a page measures the
/// real ones). The card, the processors and the screen are those of a computer that was sold (ADR 0015). `test_data`
/// lets records of origin `test` be chosen (tests only).
pub fn generate(
    request: &FingerprintRequest,
    seed: &Seed,
    catalog: &Catalog,
    test_data: bool,
    host: Option<&HostFacts>,
) -> GenerateResult<Generated> {
    let os = request.os.unwrap_or(OsName::Windows);
    let from = Choice {
        catalog,
        os,
        test_data,
        host,
        most_cores: steps::hardware::most_cores(&request.constraints, host),
    };
    let class = match request.class {
        Some(class) => class,
        None => choose_class(&from, &mut Draws::new(seed, "class"))?,
    };
    let language = lb_locale::computer(request.country.as_ref()).display;
    let (mut device, showing) = sold_parts(request, seed, &from, class)?;
    device["os"] = steps::os::os(os);
    device["browser"] = json!({"brand": "chrome", "version": "engine"});
    device["fonts"] = json!(steps::sets::fonts(catalog, os, language)?);
    device["voices"] = json!(steps::sets::voices(catalog, os, language)?);
    device["keyboard"] = json!("auto");
    class_parts(&mut device, os, class, seed);
    let device: Device = serde_json::from_value(device)
        .map_err(|e| GenerateError(format!("the generated model is invalid: {e}")))?;
    let noise = steps::seeds::noise(seed);
    Ok(Generated {
        device,
        noise,
        language: language.to_string(),
        showing,
    })
}
