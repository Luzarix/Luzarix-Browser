//! The sink of an import: documents and the key stay in memory, data files go to the staging folder (or nowhere,
//! for a preview).

use std::collections::BTreeMap;
use std::io::Write;
use std::path::PathBuf;

use lb_formats::transfer_manifest::ContentEntry;
use lb_profile_schema::{Profile, ProfileId, ProfileState};

use super::stream;
use crate::error::{TransferError, TransferResult};
use crate::limits::MAX_DOCUMENT;
use crate::paths::{EntryKind, parse};

/// Keeps documents and keys in memory, writes data files when a staging folder is given.
pub(super) struct Collector {
    pub(super) staging: Option<PathBuf>,
    pub(super) documents: BTreeMap<(ProfileId, String), Vec<u8>>,
    pub(super) buffer: Vec<u8>,
}

impl Collector {
    fn target(&self, id: &ProfileId, kind: &EntryKind) -> Option<PathBuf> {
        let folder = self.staging.as_ref()?.join(id.0.to_string());
        match kind {
            EntryKind::Passport => Some(folder.join("profile.json")),
            EntryKind::State => Some(folder.join("state.json")),
            EntryKind::Data(relative) => Some(
                relative
                    .split('/')
                    .fold(folder.join("user-data"), |p, part| p.join(part)),
            ),
            EntryKind::Key | EntryKind::Proxy | EntryKind::GpuSet => None,
        }
    }
}

impl stream::EntrySink for Collector {
    fn open(&mut self, content: &ContentEntry) -> TransferResult<Box<dyn Write + '_>> {
        let (id, kind) = parse(&content.path).ok_or_else(|| TransferError::rejected("bad path"))?;
        self.buffer.clear();
        if !matches!(kind, EntryKind::Data(_)) {
            return Ok(Box::new(&mut self.buffer));
        }
        let Some(path) = self.target(&id, &kind) else {
            return Ok(Box::new(std::io::sink()));
        };
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| TransferError::io("the staging folder", &e))?;
        }
        let file = std::fs::File::create(&path)
            .map_err(|e| TransferError::io("the staging folder", &e))?;
        Ok(Box::new(std::io::BufWriter::new(file)))
    }

    fn done(&mut self, content: &ContentEntry) -> TransferResult<()> {
        let (id, kind) = parse(&content.path).ok_or_else(|| TransferError::rejected("bad path"))?;
        if matches!(kind, EntryKind::Data(_)) {
            return Ok(());
        }
        let name = content
            .path
            .rsplit('/')
            .next()
            .unwrap_or_default()
            .to_string();
        let bytes = std::mem::take(&mut self.buffer);
        if let Some(path) = self.target(&id, &kind) {
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| TransferError::io("the staging folder", &e))?;
            }
            std::fs::write(&path, &bytes)
                .map_err(|e| TransferError::io("the staging folder", &e))?;
        }
        self.documents.insert((id, name), bytes);
        Ok(())
    }
}

impl Collector {
    /// The state of a profile in the file.
    pub(super) fn state(&self, id: &ProfileId) -> TransferResult<ProfileState> {
        let bytes = self
            .documents
            .get(&(*id, "state.json".to_string()))
            .ok_or_else(|| TransferError::rejected("no state.json"))?;
        serde_json::from_slice(bytes).map_err(|e| {
            TransferError::rejected(format!(
                "state.json of {} does not match lbp-state/1: {e}",
                id.0
            ))
        })
    }

    pub(super) fn passport(&self, id: &ProfileId) -> TransferResult<Profile> {
        let bytes = self
            .documents
            .get(&(*id, "profile.json".to_string()))
            .ok_or_else(|| TransferError::rejected("no profile.json"))?;
        if bytes.len() as u64 > MAX_DOCUMENT {
            return Err(TransferError::rejected("profile.json is too large"));
        }
        let profile: Profile = serde_json::from_slice(bytes).map_err(|e| {
            TransferError::rejected(format!(
                "profile.json of {} does not match lbp/1: {e}",
                id.0
            ))
        })?;
        if profile.id != *id {
            return Err(TransferError::rejected(
                "profile.json names another profile",
            ));
        }
        Ok(profile)
    }
}
