//! Profile transfer for the handlers: the manager's transfer key ([`identity`]), [`contacts`], the sources of an
//! export ([`sources`]), moving staged imports in ([`adopt`]), [`progress`] events and the [`continuity`] check of the
//! first start.

pub mod adopt;
pub mod contacts;
pub mod continuity;
pub mod progress;
pub mod sources;

use std::path::PathBuf;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use lb_api::{ErrorKind, ErrorObject};
use lb_diag::Secret;
use lb_transfer::{TransferError, TransferIdentity, TransferProblem};

use crate::errors::{ApiResult, error, from_store};
use crate::service::Service;

/// Name of the transfer key in `secrets.bin`.
pub const IDENTITY_TOKEN: &str = "transfer.identity";

/// The manager's transfer key, made on first use.
pub fn identity(service: &Service) -> ApiResult<TransferIdentity> {
    if let Some(stored) = service.secrets.token(IDENTITY_TOKEN).map_err(from_store)? {
        let seed: [u8; 32] = STANDARD
            .decode(stored.expose())
            .ok()
            .and_then(|bytes| bytes.try_into().ok())
            .ok_or_else(|| {
                error(
                    ErrorKind::InternalError,
                    "the stored transfer key is broken",
                )
            })?;
        return Ok(TransferIdentity::from_seed(Secret::new(seed)));
    }
    let made = TransferIdentity::generate().map_err(from_transfer)?;
    let text = Secret::new(STANDARD.encode(made.seed().expose()));
    service
        .secrets
        .set_token(IDENTITY_TOKEN, &text)
        .map_err(from_store)?;
    Ok(made)
}

/// A transfer error as an API error.
pub fn from_transfer(problem: TransferError) -> ErrorObject {
    let kind = match problem.problem {
        TransferProblem::Rejected | TransferProblem::NotForThisManager => {
            ErrorKind::TransferRejected
        }
        TransferProblem::Password => ErrorKind::Unauthorized,
        TransferProblem::Invalid => ErrorKind::InvalidParams,
        TransferProblem::Io => ErrorKind::InternalError,
    };
    error(kind, problem.message)
}

/// A new scratch folder inside `profiles/` (same disk; never read as a profile).
pub fn scratch(service: &Service, kind: &str) -> PathBuf {
    service
        .layout
        .profiles()
        .join(format!(".{kind}-{}", uuid::Uuid::new_v4()))
}

/// Removes scratch folders an interrupted transfer left behind.
pub fn clean_scratch(service: &Service) {
    let entries = std::fs::read_dir(service.layout.profiles())
        .into_iter()
        .flatten()
        .filter_map(Result::ok);
    for entry in entries {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with(".export-") || name.starts_with(".import-") {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}
