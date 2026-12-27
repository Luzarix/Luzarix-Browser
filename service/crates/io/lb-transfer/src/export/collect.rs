//! Pass one of an export: every entry of every profile, hashed. A file travels from where it lies, unless it is a SQLite
//! database to compact (its copy is in the scratch folder) or holds something of this computer (cleared in memory).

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
use crate::compact::compacted;
use crate::error::{TransferError, TransferResult};
use crate::machine_state::cleared;
use crate::paths::{EntryKind, archive_path};

/// Where the bytes of an entry come from.
#[derive(Debug)]
pub enum Source {
    /// Held in memory (documents, the key, cleared files).
    Bytes(Vec<u8>),
    /// A file of the profile, or a compact copy in the scratch folder.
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

pub(super) fn hex(bytes: &[u8]) -> String {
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

/// What a profile has besides its data, in the order of the file.
fn documents(source: &ProfileSource, with_proxy: bool) -> Vec<Planned> {
    let proxy = source.proxy_json.as_ref().filter(|_| with_proxy);
    let of = |kind, part, bytes: &[u8]| bytes_entry(source, kind, part, bytes.to_vec());
    let mut all = vec![
        of(
            EntryKind::Passport,
            TransferPart::Passport,
            &source.profile_json,
        ),
        of(EntryKind::State, TransferPart::State, &source.state_json),
        of(EntryKind::Key, TransferPart::Key, source.key.expose()),
    ];
    all.extend(proxy.map(|p| of(EntryKind::Proxy, TransferPart::Proxy, p.expose())));
    let card = source.gpu_set_json.as_ref();
    all.extend(card.map(|set| of(EntryKind::GpuSet, TransferPart::Passport, set)));
    all
}

/// Plans every entry of `sources`.
pub fn plan(
    request: &ExportRequest,
    sources: &[ProfileSource],
    map: &FileMap,
) -> TransferResult<Plan> {
    let mut plan = Plan::default();
    for (number, source) in sources.iter().enumerate() {
        plan.entries
            .extend(documents(source, request.include.proxy));
        let scratch = request.scratch.join(number.to_string());
        std::fs::create_dir_all(&scratch)
            .map_err(|e| TransferError::io("the scratch folder", &e))?;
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
        let copy = scratch.join(format!("{}", plan.entries.len()));
        let original = source.user_data.join(&relative);
        let (from, size, sha256) = prepared(&relative, original, copy, plan)
            .map_err(|e| TransferError::io(&relative, &e))?;
        let path = archive_path(&source.id, &EntryKind::Data(relative));
        plan.entries.push(Planned {
            content: entry(path, size, sha256, rule.class, rule.part, site),
            source: from,
        });
    }
    Ok(())
}

/// What travels as the file `relative`, which lies at `original`: its source, size and hash. `copy` is where a compact
/// copy may go.
fn prepared(
    relative: &str,
    original: PathBuf,
    copy: PathBuf,
    plan: &mut Plan,
) -> std::io::Result<(Source, u64, String)> {
    if let Some(bytes) = cleared(relative, &original)? {
        let (size, sha256) = (bytes.len() as u64, hex(&Sha256::digest(&bytes)));
        return Ok((Source::Bytes(bytes), size, sha256));
    }
    let compact = compacted(&original, &copy)?;
    plan.compacted += usize::from(compact);
    let file = if compact { copy } else { original };
    let (size, sha256) = hash_file(&file)?;
    Ok((Source::File(file), size, sha256))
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
