//! The library: every package once, in `<data>/extensions/<package>/{package.json, files/}`.

use std::fs::File;
use std::io::{BufReader, Cursor, Read};
use std::path::{Path, PathBuf};
use std::time::Duration;

use lb_api::methods::extensions::library::PackageId;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::error::{ExtensionError, ExtensionProblem, ExtensionResult};
use crate::identity::{key_from_text, key_text};
use crate::tree::{MAX_ARCHIVE, files_of};
use crate::{archive, crx, folder, icon, manifest};

/// Folders of packages that are being taken in.
const INCOMING: &str = ".incoming-";

/// How long an incoming folder may stay: a longer one was left by a service that ended in the middle.
const STALE: Duration = Duration::from_secs(24 * 3600);

/// A package of the library.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Package {
    /// Id: the beginning of the hash of its files.
    pub id: PackageId,
    /// Name in its default language.
    pub name: String,
    /// Version.
    pub version: String,
    /// Public key of its author; None when it brings none.
    pub key: Option<Vec<u8>>,
    /// Signed by the Chrome Web Store.
    pub from_store: bool,
    /// Size of its files.
    pub size_bytes: u64,
    /// Its files.
    pub files: PathBuf,
}

/// `package.json`.
#[derive(Debug, Serialize, Deserialize)]
struct Record {
    name: String,
    version: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    key: Option<String>,
    from_store: bool,
    size_bytes: u64,
}

/// The library's folder.
#[derive(Debug, Clone)]
pub struct Library {
    root: PathBuf,
}

impl Library {
    /// The library in `root`; the folder is made with the first package.
    pub fn in_folder(root: PathBuf) -> Library {
        Library { root }
    }

    /// Takes in the extension at `source`: a folder, a `.crx` or a `.zip` file. The same files give the same package.
    pub fn add(&self, source: &Path) -> ExtensionResult<Package> {
        self.sweep();
        let incoming = Incoming(self.root.join(format!("{INCOMING}{}", Uuid::new_v4())));
        let files = incoming.0.join("files");
        std::fs::create_dir_all(&files).map_err(|e| library(&e))?;
        let signed = unpack(source, &files)?;
        let manifest = manifest::read(&files)?;
        let key = signed.as_ref().map(|s| s.key.clone()).or(manifest.key);
        let (id, size_bytes) = content_id(&files, key.as_deref())?;
        let record = Record {
            name: manifest.name,
            version: manifest.version,
            key: key.as_deref().map(key_text),
            from_store: signed.is_some_and(|s| s.from_store),
            size_bytes,
        };
        let text = serde_json::to_vec_pretty(&record).unwrap_or_default();
        std::fs::write(incoming.0.join("package.json"), text).map_err(|e| library(&e))?;
        let place = self.root.join(&id.0);
        if self.get(&id).is_err() {
            let _ = std::fs::remove_dir_all(&place);
            if let Err(error) = std::fs::rename(&incoming.0, &place) {
                // Another call may have brought the same package in the meantime.
                return self.get(&id).map_err(|_| library(&error));
            }
        }
        self.get(&id)
    }

    /// The package `id`.
    pub fn get(&self, id: &PackageId) -> ExtensionResult<Package> {
        let missing = || {
            ExtensionError::new(
                ExtensionProblem::Missing,
                format!("the library has no package {}", id.0),
            )
        };
        if !is_package(&id.0) {
            return Err(missing());
        }
        let place = self.root.join(&id.0);
        let bytes = std::fs::read(place.join("package.json")).map_err(|_| missing())?;
        let record: Record = serde_json::from_slice(&bytes).map_err(|_| missing())?;
        Ok(Package {
            id: id.clone(),
            name: record.name,
            version: record.version,
            key: record.key.as_deref().and_then(key_from_text),
            from_store: record.from_store,
            size_bytes: record.size_bytes,
            files: place.join("files"),
        })
    }

    /// Every package, by name and version.
    pub fn list(&self) -> Vec<Package> {
        let entries = std::fs::read_dir(&self.root)
            .into_iter()
            .flatten()
            .flatten();
        let mut all: Vec<Package> = entries
            .filter_map(|entry| entry.file_name().into_string().ok())
            .filter_map(|name| self.get(&PackageId(name)).ok())
            .collect();
        all.sort_by(|a, b| (&a.name, &a.version, &a.id).cmp(&(&b.name, &b.version, &b.id)));
        all
    }

    /// Forgets the package `id`.
    pub fn remove(&self, id: &PackageId) -> ExtensionResult<()> {
        let package = self.get(id)?;
        let place = self.root.join(&package.id.0);
        // The record goes first: a package that is half deleted is not one any more.
        std::fs::remove_file(place.join("package.json")).map_err(|e| library(&e))?;
        std::fs::remove_dir_all(place).map_err(|e| library(&e))
    }

    fn sweep(&self) {
        let entries = std::fs::read_dir(&self.root)
            .into_iter()
            .flatten()
            .flatten();
        for entry in entries {
            let left = entry.file_name().to_string_lossy().starts_with(INCOMING);
            let old = entry
                .metadata()
                .and_then(|m| m.modified())
                .is_ok_and(|at| at.elapsed().is_ok_and(|age| age > STALE));
            if left && old {
                let _ = std::fs::remove_dir_all(entry.path());
            }
        }
    }
}

impl Package {
    /// Its icon as a `data:` URL.
    pub fn icon(&self) -> Option<String> {
        icon::of(&self.files, &manifest::read(&self.files).ok()?)
    }
}

/// A package being taken in; what is left of it goes when the work ends.
#[derive(Debug)]
struct Incoming(PathBuf);

impl Drop for Incoming {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn library(error: &std::io::Error) -> ExtensionError {
    ExtensionError::io("the extension library", error)
}

fn is_package(id: &str) -> bool {
    id.len() == 32
        && id
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Unpacks `source` into `files`; a CRX file also gives its signer.
fn unpack(source: &Path, files: &Path) -> ExtensionResult<Option<crx::Signed>> {
    let unreadable = |e: std::io::Error| match e.kind() {
        std::io::ErrorKind::NotFound => ExtensionError::new(
            ExtensionProblem::Missing,
            format!("{} does not exist", source.display()),
        ),
        _ => ExtensionError::io("the extension's file", &e),
    };
    let about = std::fs::metadata(source).map_err(unreadable)?;
    if about.is_dir() {
        return folder::take(source, files).map(|()| None);
    }
    let mut head = Vec::new();
    let file = File::open(source).map_err(unreadable)?;
    file.take(4).read_to_end(&mut head).map_err(unreadable)?;
    let file = File::open(source).map_err(unreadable)?;
    if head == crx::MAGIC {
        let signed = crx::verify(file)?;
        archive::unpack(Cursor::new(signed.zip()), files)?;
        return Ok(Some(signed));
    }
    if head != b"PK\x03\x04" {
        return Err(ExtensionError::new(
            ExtensionProblem::Kind,
            "not an extension: a folder with a manifest.json, a .crx or a .zip file is needed",
        ));
    }
    if about.len() > MAX_ARCHIVE {
        return Err(ExtensionError::new(
            ExtensionProblem::Limits,
            "the archive is larger than 256 MiB",
        ));
    }
    archive::unpack(BufReader::new(file), files).map(|()| None)
}

/// The id of a package (its files with their names, and its key) and the size of its files.
fn content_id(files: &Path, key: Option<&[u8]>) -> ExtensionResult<(PackageId, u64)> {
    let mut whole = Sha256::new();
    let mut size = 0;
    whole.update(Sha256::digest(key.unwrap_or_default()));
    for path in files_of(files).map_err(|e| library(&e))? {
        let bytes = std::fs::read(files.join(&path)).map_err(|e| library(&e))?;
        size += bytes.len() as u64;
        whole.update(Sha256::digest(path.as_bytes()));
        whole.update(Sha256::digest(&bytes));
    }
    let hash = whole.finalize();
    let id = hash.iter().take(16).map(|b| format!("{b:02x}")).collect();
    Ok((PackageId(id), size))
}
