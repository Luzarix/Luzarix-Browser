//! Fingerprints: a model to look at before a profile is created with it.

use lb_api::methods::fingerprint::generate::{
    FingerprintGenerate, FingerprintRequest, GeneratedFingerprint,
};
use tauri::State;

use crate::error::AppResult;
use crate::service::ServiceLink;

/// `fingerprint.generate`: a plausible model for the request with a fresh seed, and the validator's report of it.
#[tauri::command(rename_all = "snake_case")]
pub async fn fingerprint_generate(
    link: State<'_, ServiceLink>,
    request: FingerprintRequest,
) -> AppResult<GeneratedFingerprint> {
    link.call::<FingerprintGenerate>(&request).await
}
