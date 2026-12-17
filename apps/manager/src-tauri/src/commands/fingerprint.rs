//! Fingerprints: a model to look at before a profile is created with it, the validator's report of a model being
//! edited, and the catalogue sets to choose from.

use lb_api::methods::fingerprint::catalog_list::{
    CatalogList, CatalogListParams, FingerprintCatalogList,
};
use lb_api::methods::fingerprint::generate::{
    FingerprintGenerate, FingerprintRequest, GeneratedFingerprint,
};
use lb_api::methods::fingerprint::validate::{FingerprintValidate, ValidateParams};
use lb_profile_schema::ValidationReport;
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

/// `fingerprint.validate`: score and findings of a model as it is being edited.
#[tauri::command(rename_all = "snake_case")]
pub async fn fingerprint_validate(
    link: State<'_, ServiceLink>,
    params: ValidateParams,
) -> AppResult<ValidationReport> {
    link.call::<FingerprintValidate>(&params).await
}

/// `fingerprint.catalog.list`: the GPU, font and voice sets to choose from.
#[tauri::command(rename_all = "snake_case")]
pub async fn fingerprint_catalog(
    link: State<'_, ServiceLink>,
    params: CatalogListParams,
) -> AppResult<CatalogList> {
    link.call::<FingerprintCatalogList>(&params).await
}
