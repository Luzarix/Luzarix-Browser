//! The device model of profiles created before the generator exists (stage B2): a common Windows 11 desktop. The
//! generator replaces this module; the validator checks every model either way.

use lb_profile_schema::Device;
use lb_profile_schema::Seed;
use lb_profile_schema::noise::Noise;

use crate::errors::{ApiResult, error};

const WINDOWS_DESKTOP: &str = include_str!("device_defaults/windows_desktop.json");

/// The default Windows 11 desktop model.
pub fn windows_desktop() -> ApiResult<Device> {
    serde_json::from_str(WINDOWS_DESKTOP).map_err(|problem| {
        error(
            lb_api::ErrorKind::InternalError,
            format!("default model: {problem}"),
        )
    })
}

/// Noise settings with a fresh random seed (or the given one).
pub fn noise(seed: Option<Seed>) -> ApiResult<Noise> {
    let seed = match seed {
        Some(seed) => seed,
        None => {
            let mut bytes = [0u8; Seed::LEN];
            getrandom::fill(&mut bytes)
                .map_err(|problem| error(lb_api::ErrorKind::InternalError, problem.to_string()))?;
            Seed::from_bytes(bytes)
        }
    };
    Ok(Noise {
        seed,
        canvas: true,
        webgl: true,
        audio: true,
        client_rects: false,
    })
}
