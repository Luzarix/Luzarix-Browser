//! The fingerprint template string `lbm1:<base64url(zstd(json))>`: a profile's model, noise, locale and behaviour,
//! without any site data. Pasted into another manager it makes "the same computer", clean.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use lb_formats::template::{FingerprintTemplate, TEMPLATE_PREFIX, TemplateFormat};
use lb_profile_schema::Profile;

use crate::compress::{compress_bytes, decompress_bytes};
use crate::error::{TransferError, TransferResult};

/// Largest template JSON.
pub const MAX_TEMPLATE: u64 = 256 << 10;

/// The template of a profile.
pub fn of_profile(profile: &Profile) -> FingerprintTemplate {
    FingerprintTemplate {
        format: TemplateFormat::default(),
        device: profile.device.clone(),
        noise: profile.noise.clone(),
        locale: profile.locale.clone(),
        behavior: profile.behavior,
    }
}

/// The template as a string.
pub fn encode(template: &FingerprintTemplate) -> String {
    let json = serde_json::to_vec(template).unwrap_or_default();
    format!(
        "{TEMPLATE_PREFIX}{}",
        URL_SAFE_NO_PAD.encode(compress_bytes(&json))
    )
}

/// Reads a template string.
pub fn decode(text: &str) -> TransferResult<FingerprintTemplate> {
    let body = text
        .trim()
        .strip_prefix(TEMPLATE_PREFIX)
        .ok_or_else(|| TransferError::rejected("not a template (lbm1:…)"))?;
    let packed = URL_SAFE_NO_PAD
        .decode(body)
        .map_err(|_| TransferError::rejected("the template is not base64url"))?;
    let json = decompress_bytes(&packed, MAX_TEMPLATE)?;
    serde_json::from_slice(&json)
        .map_err(|e| TransferError::rejected(format!("the template does not match lbm/1: {e}")))
}
