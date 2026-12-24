//! Pass one of an export: every entry of every profile, snapshotted (data files are copied — SQLite compacted — into
//! the scratch folder and cleared of what belongs to this computer, so the archive matches the hashes) and hashed.

use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use lb_api::methods::profiles::export::ExportInclude;
use lb_control::digest::Sha256Hex;
use lb_formats::file_map::{FileClass, FileMap, TransferPart};
use lb_formats::signature::{Signature, SignatureAlgorithm};
use lb_formats::transfer_manifest::ContentEntry;
use sha2::{Digest, Sha256};

use super::{ExportRequest, ProfileSource};
use crate::compact::{Copied, copy};
use crate::error::{TransferError, TransferResult};
use crate::machine_state::leave_behind;
use crate::paths::{EntryKind, archive_path};

/// Where the bytes of an entry come from.
#[derive(Debug)]
pub enum Source {
    /// Held in memory (documents, the key).
    Bytes(Vec<u8>),
    /// A snapshot in the scratch folder.
    File(PathBuf),
}

/// One entry to write.
#[derive(Debug)]
pub struct Planned {
    /// Its manifest line.
    pub content: ContentEntry,
    /// Its bytes.
    pub source: Source,
}

/// Every entry, in archive order.
#[derive(Debug, Default)]
pub struct Plan {
    /// The entries.
    pub entries: Vec<Planned>,
    /// Files outside the file map.
    pub unmapped: Vec<String>,
    /// Compacted databases.
    pub compacted: usize,
}

/// The signature member before signing (replaced by the real one).
pub fn placeholder_signature() -> Signature {
    Signature {
        algorithm: SignatureAlgorithm::Ed25519,
        public_key: STANDARD.encode([0u8; 32]),
        value: STANDARD.encode([0u8; 64]),
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn hash_file(path: &Path) -> std::io::Result<(u64, String)> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; 1 << 16];
    let mut size = 0u64;
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            return Ok((size, hex(&hasher.finalize())));
        }
        size += read as u64;
        hasher.update(&buffer[..read]);
    }
}

fn entry(
    path: String,
    size: u64,
    sha256: String,
    class: FileClass,
    part: TransferPart,
    site: Option<String>,
) -> ContentEntry {
    ContentEntry {
        path,
        size,
        sha256: Sha256Hex(sha256),
        class,
        part,
        site,
    }
}

fn bytes_entry(
    source: &ProfileSource,
    kind: EntryKind,
    part: TransferPart,
    bytes: Vec<u8>,
) -> Planned {
    let content = entry(
        archive_path(&source.id, &kind),
        bytes.len() as u64,
        hex(&Sha256::digest(&bytes)),
        FileClass::Data,
        part,
        None,
    );
    Planned {
        content,
        source: Source::Bytes(bytes),
    }
}

/// Plans every entry of `sources`.
pub fn plan(
    request: &ExportRequest,
    sources: &[ProfileSource],
    map: &FileMap,
) -> TransferResult<Plan> {
    let mut plan = Plan::default();
    for (number, source) in sources.iter().enumerate() {
        plan.entries.push(bytes_entry(
            source,
            EntryKind::Passport,
            TransferPart::Passport,
            source.profile_json.clone(),
        ));
        plan.entries.push(bytes_entry(
            source,
            EntryKind::State,
            TransferPart::State,
            source.state_json.clone(),
        ));
        plan.entries.push(bytes_entry(
            source,
            EntryKind::Key,
            TransferPart::Key,
            source.key.expose().to_vec(),
        ));
        if let Some(proxy) = source.proxy_json.as_ref().filter(|_| request.include.proxy) {
            plan.entries.push(bytes_entry(
                source,
                EntryKind::Proxy,
                TransferPart::Proxy,
                proxy.expose().clone(),
            ));
        }
        let scratch = request.scratch.join(number.to_string());
        data_entries(request, source, map, &scratch, &mut plan)?;
    }
    Ok(plan)
}

fn wanted(include: &ExportInclude, class: FileClass, part: TransferPart) -> bool {
    match (class, part) {
        (FileClass::Local, _) | (_, TransferPart::Local) => false,
        (FileClass::Cache, _) | (_, TransferPart::Caches) => include.caches,
        (_, TransferPart::History) => include.history,
        (_, TransferPart::Passwords) => include.passwords,
        (_, TransferPart::Extensions) => include.extensions,
        _ => true,
    }
}

fn data_entries(
    request: &ExportRequest,
    source: &ProfileSource,
    map: &FileMap,
    scratch: &Path,
    plan: &mut Plan,
) -> TransferResult<()> {
    for relative in files_under(&source.user_data) {
        let Some(rule) = crate::file_map::classify(map, &relative) else {
            plan.unmapped.push(relative);
            continue;
        };
        let site = crate::file_map::site_of(&relative);
        let excluded = site
            .as_ref()
            .is_some_and(|s| request.exclude_sites.contains(s));
        if excluded || !wanted(&request.include, rule.class, rule.part) {
            continue;
        }
        let snapshot = scratch.join(format!("{}", plan.entries.len()));
        std::fs::create_dir_all(scratch)
            .map_err(|e| TransferError::io("the scratch folder", &e))?;
        let original = source.user_data.join(&relative);
        if copy(&original, &snapshot).map_err(|e| TransferError::io(&relative, &e))?
            == Copied::Compacted
        {
            plan.compacted += 1;
        }
        leave_behind(&relative, &snapshot).map_err(|e| TransferError::io(&relative, &e))?;
        let (size, sha256) = hash_file(&snapshot).map_err(|e| TransferError::io(&relative, &e))?;
        let path = archive_path(&source.id, &EntryKind::Data(relative));
        let content = entry(path, size, sha256, rule.class, rule.part, site);
        plan.entries.push(Planned {
            content,
            source: Source::File(snapshot),
        });
    }
    Ok(())
}

/// Regular files under `root` as sorted `/`-separated relative paths (links are not followed).
pub fn files_under(root: &Path) -> Vec<String> {
    let mut found = Vec::new();
    let mut folders = vec![(root.to_path_buf(), String::new())];
    while let Some((folder, prefix)) = folders.pop() {
        for entry in std::fs::read_dir(&folder)
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
        {
            let name = entry.file_name().to_string_lossy().into_owned();
            let relative = if prefix.is_empty() {
                name
            } else {
                format!("{prefix}/{name}")
            };
            match entry.file_type() {
                Ok(kind) if kind.is_dir() => folders.push((entry.path(), relative)),
                Ok(kind) if kind.is_file() => found.push(relative),
                _ => {}
            }
        }
    }
    found.sort();
    found
}
