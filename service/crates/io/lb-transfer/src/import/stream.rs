//! Reading a transfer file: decrypt, decompress, the signed manifest first and checked, then every entry against
//! its manifest line (regular file, size, SHA-256; none unlisted, none twice, none missing).

use std::collections::HashSet;
use std::fs::File;
use std::io::{BufReader, Read, Write};
use std::path::Path;

use lb_diag::Secret;
use lb_formats::transfer_manifest::{ContentEntry, TransferManifest};
use sha2::{Digest, Sha256};

use super::checks::{Contents, check};
use crate::error::{TransferError, TransferResult};
use crate::export::archive::MANIFEST_ENTRY;
use crate::identity::TransferIdentity;
use crate::limits::MAX_MANIFEST;
use crate::progress::Counting;

/// An opened file: the checked manifest and who signed it.
#[derive(Debug, Clone)]
pub struct Opened {
    /// The manifest.
    pub manifest: TransferManifest,
    /// The signer's Ed25519 public key.
    pub signer: [u8; 32],
    /// Size of the file.
    pub file_size: u64,
}

/// What to do with each entry's bytes.
pub trait EntrySink {
    /// A writer for the entry (or None to only check it).
    fn open(&mut self, content: &ContentEntry) -> TransferResult<Box<dyn Write + '_>>;
    /// The entry was written and checked.
    fn done(&mut self, content: &ContentEntry) -> TransferResult<()>;
}

fn refused(message: impl Into<String>) -> TransferError {
    TransferError::rejected(message)
}

/// Reads the whole file, handing every entry to `sink` and the bytes read (done, in all) to `progress`; returns the
/// opened manifest.
pub fn read(
    path: &Path,
    identity: &TransferIdentity,
    password: Option<&Secret<String>>,
    sink: &mut dyn EntrySink,
    progress: impl FnMut(u64, u64),
) -> TransferResult<Opened> {
    let file = File::open(path).map_err(|e| TransferError::io("the transfer file", &e))?;
    let file_size = file.metadata().map(|m| m.len()).unwrap_or(0);
    let input = BufReader::new(Counting::new(file, file_size, progress));
    let decrypted = crate::crypto::encryption::decrypt(input, identity, password)?;
    let content = crate::compress::decompress(decrypted)?;
    let mut archive = tar::Archive::new(content);
    let mut entries = archive
        .entries()
        .map_err(|e| refused(format!("the archive is broken: {e}")))?;
    let mut first = entries
        .next()
        .ok_or_else(|| refused("the archive is empty"))?
        .map_err(|e| refused(e.to_string()))?;
    if first.path_bytes().as_ref() != MANIFEST_ENTRY.as_bytes() || first.size() > MAX_MANIFEST {
        return Err(refused("the archive does not start with its manifest"));
    }
    let mut bytes = Vec::new();
    (&mut first)
        .take(MAX_MANIFEST)
        .read_to_end(&mut bytes)
        .map_err(|e| refused(e.to_string()))?;
    let (manifest, signer) = crate::crypto::signature::verified(&bytes)?;
    let map = crate::file_map::builtin();
    let contents = check(&manifest, file_size, &map)?;
    let mut seen = HashSet::new();
    for entry in entries {
        let entry = entry.map_err(|e| refused(format!("the archive is broken: {e}")))?;
        let content = expected(&entry, &contents, &mut seen)?;
        copy_checked(entry, content, sink)?;
    }
    if seen.len() != contents.len() {
        return Err(refused("entries listed in the manifest are missing"));
    }
    Ok(Opened {
        manifest: manifest.clone(),
        signer,
        file_size,
    })
}

fn expected<'a, R: Read>(
    entry: &tar::Entry<'_, R>,
    contents: &Contents<'a>,
    seen: &mut HashSet<String>,
) -> TransferResult<&'a ContentEntry> {
    let path = String::from_utf8(entry.path_bytes().into_owned())
        .map_err(|_| refused("an entry path is not UTF-8"))?;
    if entry.header().entry_type() != tar::EntryType::Regular {
        return Err(refused(format!("{path} is not a regular file")));
    }
    let content = contents
        .get(path.as_str())
        .ok_or_else(|| refused(format!("{path} is not in the manifest")))?;
    if !seen.insert(path.clone()) {
        return Err(refused(format!("{path} appears twice")));
    }
    if entry.size() != content.size {
        return Err(refused(format!("{path} is not the size the manifest says")));
    }
    Ok(content)
}

fn copy_checked<R: Read>(
    entry: tar::Entry<'_, R>,
    content: &ContentEntry,
    sink: &mut dyn EntrySink,
) -> TransferResult<()> {
    let mut hasher = Sha256::new();
    let mut size = 0u64;
    {
        let mut out = sink.open(content)?;
        let mut limited = entry.take(content.size + 1);
        let mut buffer = vec![0u8; 1 << 16];
        loop {
            let read = limited
                .read(&mut buffer)
                .map_err(|e| refused(format!("{}: {e}", content.path)))?;
            if read == 0 {
                break;
            }
            size += read as u64;
            hasher.update(&buffer[..read]);
            out.write_all(&buffer[..read])
                .map_err(|e| TransferError::io(&content.path, &e))?;
        }
        out.flush()
            .map_err(|e| TransferError::io(&content.path, &e))?;
    }
    let digest: String = hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    if size != content.size || digest != content.sha256.0 {
        return Err(refused(format!(
            "{} does not match its SHA-256 in the manifest",
            content.path
        )));
    }
    sink.done(content)
}
