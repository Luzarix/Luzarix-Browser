//! Export: stopped profiles → one `.lbprofile`. Pass one hashes every entry ([`collect`]); the signed manifest goes
//! first; pass two reads them again as one tar ([`archive`]) through zstd and age into the file ([`writer`]). The caller
//! keeps the profiles from changing meanwhile; a file that changed all the same ends the export.

pub mod archive;
pub mod collect;
mod sizes;
pub mod writer;

pub use sizes::{Sizes, sizes};

use std::path::PathBuf;

use lb_api::methods::profiles::export::{ExportInclude, TransferMode};
use lb_control::digest::ContinuityDigest;
use lb_diag::Secret;
use lb_formats::transfer_manifest::{
    ManifestProfile, TransferFormat, TransferManifest, TransferSender,
};
use lb_profile_schema::profile::ProfileName;
use lb_profile_schema::{EngineVersion, ProfileId, Timestamp};

use crate::crypto::encryption::Protect;
use crate::error::{TransferError, TransferProblem, TransferResult};
use crate::identity::TransferIdentity;
use crate::limits::MAX_PROFILES;

/// One stopped profile as the service hands it over.
#[derive(Debug)]
pub struct ProfileSource {
    /// Id.
    pub id: ProfileId,
    /// Name.
    pub name: ProfileName,
    /// Revision of `profile.json`.
    pub revision: u64,
    /// Highest engine it has used.
    pub highest_engine: Option<EngineVersion>,
    /// `profile.json` as stored.
    pub profile_json: Vec<u8>,
    /// `state.json` as stored.
    pub state_json: Vec<u8>,
    /// The data key.
    pub key: Secret<[u8; 32]>,
    /// `proxy.json` (the proxy with its password), when the profile has one.
    pub proxy_json: Option<Secret<Vec<u8>>>,
    /// `gpu-set.json`: the catalogue record of its graphics card, which the recipient's catalogue may lack.
    pub gpu_set_json: Option<Vec<u8>>,
    /// The engine's `user-data` folder.
    pub user_data: PathBuf,
    /// The continuity digest taken when the profile last stopped.
    pub digest: Option<ContinuityDigest>,
}

/// What to write.
#[derive(Debug)]
pub struct ExportRequest {
    /// The file to write (replaced atomically).
    pub to: PathBuf,
    /// Optional parts.
    pub include: ExportInclude,
    /// Encryption.
    pub protect: Protect,
    /// Hand over or copy.
    pub mode: TransferMode,
    /// Sites left out.
    pub exclude_sites: Vec<String>,
    /// The sender as the manifest names it.
    pub sender: TransferSender,
    /// An empty scratch folder on the same disk as the profiles (removed afterwards).
    pub scratch: PathBuf,
}

/// The written file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportOutcome {
    /// Its size.
    pub size: u64,
    /// Its SHA-256, hex.
    pub sha256: String,
    /// Files of `user-data` the file map does not know (left out).
    pub unmapped: Vec<String>,
    /// SQLite databases compacted on the way.
    pub compacted: usize,
}

fn now() -> Timestamp {
    Timestamp(
        time::OffsetDateTime::now_utc()
            .replace_nanosecond(0)
            .unwrap_or(time::OffsetDateTime::UNIX_EPOCH),
    )
}

fn highest(sources: &[ProfileSource]) -> EngineVersion {
    let versions = sources.iter().filter_map(|s| s.highest_engine.clone());
    versions
        .max_by_key(|v| v.parts().unwrap_or_default())
        .unwrap_or_else(|| EngineVersion("0.0.0.0".into()))
}

/// Writes `sources` to `request.to`; `progress(done, total)` follows the bytes packed.
pub fn export(
    request: &ExportRequest,
    sources: &[ProfileSource],
    identity: &TransferIdentity,
    progress: impl FnMut(u64, u64),
) -> TransferResult<ExportOutcome> {
    if sources.is_empty() || sources.len() > MAX_PROFILES {
        return Err(TransferError::new(
            TransferProblem::Invalid,
            "export 1 to 1000 profiles",
        ));
    }
    std::fs::create_dir_all(&request.scratch)
        .map_err(|e| TransferError::io("the scratch folder", &e))?;
    let result = export_in(request, sources, identity, progress);
    let _ = std::fs::remove_dir_all(&request.scratch);
    result
}

fn export_in(
    request: &ExportRequest,
    sources: &[ProfileSource],
    identity: &TransferIdentity,
    progress: impl FnMut(u64, u64),
) -> TransferResult<ExportOutcome> {
    let map = crate::file_map::builtin();
    let plan = collect::plan(request, sources, &map)?;
    let manifest = TransferManifest {
        format: TransferFormat::default(),
        created_at: now(),
        mode: request.mode,
        include: request.include.clone(),
        sender: request.sender.clone(),
        min_engine: highest(sources),
        profiles: sources.iter().map(manifest_profile).collect(),
        contents: plan.entries.iter().map(|e| e.content.clone()).collect(),
        digests: sources
            .iter()
            .filter_map(|s| s.digest.clone().map(|d| (s.id, d)))
            .collect(),
        signature: collect::placeholder_signature(),
    };
    let signed = crate::crypto::signature::signed_bytes(&manifest, identity)?;
    let (size, sha256) = writer::write(request, &signed, &plan.entries, progress)?;
    Ok(ExportOutcome {
        size,
        sha256,
        unmapped: plan.unmapped,
        compacted: plan.compacted,
    })
}

fn manifest_profile(source: &ProfileSource) -> ManifestProfile {
    ManifestProfile {
        id: source.id,
        name: source.name.clone(),
        revision: source.revision,
        highest_engine: source.highest_engine.clone(),
    }
}
