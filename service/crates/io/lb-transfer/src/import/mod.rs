//! Import of a file from someone else's hands: [`checks`] of the manifest, [`stream`] reading with hashes, then a
//! preview (nothing written) or an unpack into a staging folder (`staging/<id>/profile.json`, `state.json`,
//! `user-data/…`; the key and the proxy stay in memory). The caller moves each staged profile in atomically.

pub mod checks;
mod collector;
pub mod stream;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use lb_diag::Secret;
use lb_profile_schema::{Profile, ProfileId, ProfileState};

use crate::error::{TransferError, TransferResult};
use crate::identity::TransferIdentity;
use crate::paths::parse;
use collector::Collector;
pub use stream::Opened;

/// A profile as the preview shows it.
#[derive(Debug, Clone)]
pub struct PreviewProfile {
    /// Its passport.
    pub profile: Profile,
    /// Its state as the sender left it (pinned resolved values).
    pub state: ProfileState,
    /// The file carries its proxy.
    pub has_proxy: bool,
    /// Bytes by transfer part (`site_data`, `history`, …).
    pub parts: BTreeMap<String, u64>,
    /// Bytes of site data by site.
    pub sites: BTreeMap<String, u64>,
    /// Extensions it carries.
    pub extensions: Vec<String>,
}

/// A staged profile.
#[derive(Debug)]
pub struct StagedProfile {
    /// Its passport.
    pub profile: Profile,
    /// `staging/<id>`: `profile.json`, `state.json`, `user-data/`.
    pub folder: PathBuf,
    /// The data key.
    pub key: Secret<[u8; 32]>,
    /// `proxy.json`, when the file carries the proxy.
    pub proxy_json: Option<Secret<Vec<u8>>>,
    /// `gpu-set.json`: the catalogue record of its graphics card.
    pub gpu_set_json: Option<Vec<u8>>,
}

pub(crate) fn part_name(part: lb_formats::file_map::TransferPart) -> String {
    serde_json::to_value(part)
        .ok()
        .and_then(|v| v.as_str().map(str::to_owned))
        .unwrap_or_default()
}

fn describe(
    opened: &Opened,
    id: &ProfileId,
    profile: Profile,
    state: ProfileState,
) -> PreviewProfile {
    let has_proxy = opened
        .manifest
        .contents
        .iter()
        .any(|c| c.path == crate::paths::archive_path(id, &crate::paths::EntryKind::Proxy));
    let mut preview = PreviewProfile {
        profile,
        state,
        has_proxy,
        parts: BTreeMap::new(),
        sites: BTreeMap::new(),
        extensions: Vec::new(),
    };
    for content in opened
        .manifest
        .contents
        .iter()
        .filter(|c| parse(&c.path).is_some_and(|(owner, _)| owner == *id))
    {
        *preview.parts.entry(part_name(content.part)).or_default() += content.size;
        if let Some(site) = &content.site {
            *preview.sites.entry(site.clone()).or_default() += content.size;
        }
        if let Some(extension) = crate::file_map::extension_of(&content.path)
            && !preview.extensions.contains(&extension)
        {
            preview.extensions.push(extension);
        }
    }
    preview
}

/// Opens and checks the whole file without writing anything.
pub fn preview(
    path: &Path,
    identity: &TransferIdentity,
    password: Option<&Secret<String>>,
) -> TransferResult<(Opened, Vec<PreviewProfile>)> {
    let mut collector = Collector {
        staging: None,
        documents: BTreeMap::new(),
        buffer: Vec::new(),
    };
    let opened = stream::read(path, identity, password, &mut collector, |_, _| ())?;
    let mut profiles = Vec::new();
    for listed in &opened.manifest.profiles {
        let (profile, state) = (
            collector.passport(&listed.id)?,
            collector.state(&listed.id)?,
        );
        profiles.push(describe(&opened, &listed.id, profile, state));
    }
    Ok((opened, profiles))
}

/// Checks the file and unpacks it into `staging` (which must be empty; removed again on any error). `progress` hears
/// the bytes of the file read and in all.
pub fn unpack(
    path: &Path,
    identity: &TransferIdentity,
    password: Option<&Secret<String>>,
    staging: &Path,
    progress: impl FnMut(u64, u64),
) -> TransferResult<(Opened, Vec<StagedProfile>)> {
    std::fs::create_dir_all(staging).map_err(|e| TransferError::io("the staging folder", &e))?;
    let result = unpack_in(path, identity, password, staging, progress);
    if result.is_err() {
        let _ = std::fs::remove_dir_all(staging);
    }
    result
}

fn unpack_in(
    path: &Path,
    identity: &TransferIdentity,
    password: Option<&Secret<String>>,
    staging: &Path,
    progress: impl FnMut(u64, u64),
) -> TransferResult<(Opened, Vec<StagedProfile>)> {
    let mut collector = Collector {
        staging: Some(staging.to_path_buf()),
        documents: BTreeMap::new(),
        buffer: Vec::new(),
    };
    let opened = stream::read(path, identity, password, &mut collector, progress)?;
    let mut profiles = Vec::new();
    for listed in &opened.manifest.profiles {
        let id = listed.id;
        let profile = collector.passport(&id)?;
        let key_bytes = collector
            .documents
            .remove(&(id, "key".to_string()))
            .unwrap_or_default();
        let key: [u8; 32] = key_bytes
            .try_into()
            .map_err(|_| TransferError::rejected("the data key must be 32 bytes"))?;
        let proxy_json = collector
            .documents
            .remove(&(id, "proxy.json".to_string()))
            .map(Secret::new);
        let gpu_set_json = collector
            .documents
            .remove(&(id, crate::paths::GPU_SET.to_string()));
        let folder = staging.join(id.0.to_string());
        profiles.push(StagedProfile {
            profile,
            folder,
            key: Secret::new(key),
            proxy_json,
            gpu_set_json,
        });
    }
    Ok((opened, profiles))
}
