//! Unpacking an engine zip: every entry must stay inside the target folder (no `..`, no absolute names); sizes and
//! counts are limited.

use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use crate::error::{UpdateError, UpdateProblem};

/// Most entries in an engine archive.
pub const MAX_ENTRIES: usize = 50_000;

/// Most bytes an engine archive may unpack to.
pub const MAX_UNPACKED: u64 = 16 << 30;

fn refused(message: impl Into<String>) -> UpdateError {
    UpdateError::new(UpdateProblem::Archive, message)
}

/// Unpacks `archive` into the empty folder `target`; returns the bytes written.
pub fn unpack(archive: &Path, target: &Path) -> Result<u64, UpdateError> {
    let file = File::open(archive).map_err(|e| UpdateError::io("the archive", &e))?;
    let mut zip =
        zip::ZipArchive::new(file).map_err(|e| refused(format!("the archive is broken: {e}")))?;
    if zip.len() > MAX_ENTRIES {
        return Err(refused("the archive has too many entries"));
    }
    let mut total = 0u64;
    for index in 0..zip.len() {
        let mut entry = zip
            .by_index(index)
            .map_err(|e| refused(format!("the archive is broken: {e}")))?;
        let name = entry.name().map(|n| n.into_owned()).unwrap_or_default();
        let path = target.join(inside(&name, entry.enclosed_name())?);
        if entry.is_dir() {
            std::fs::create_dir_all(&path).map_err(|e| UpdateError::io("the engine folder", &e))?;
            continue;
        }
        total += entry.size();
        if total > MAX_UNPACKED {
            return Err(refused("the archive unpacks to more than 16 GiB"));
        }
        write_entry(&mut entry, &name, &path)?;
    }
    Ok(total)
}

/// The relative path of an entry, or why it would leave the folder.
fn inside(name: &str, enclosed: Option<PathBuf>) -> Result<PathBuf, UpdateError> {
    let absolute = name.starts_with(['/', '\\']) || name.contains(':');
    enclosed
        .filter(|_| !absolute)
        .ok_or_else(|| refused(format!("the entry {name:?} leaves the engine folder")))
}

fn write_entry(
    entry: &mut zip::read::ZipFile<'_, File>,
    name: &str,
    path: &Path,
) -> Result<(), UpdateError> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| UpdateError::io("the engine folder", &e))?;
    }
    let size = entry.size();
    let mut out = File::create(path).map_err(|e| UpdateError::io("an engine file", &e))?;
    let written = io::copy(&mut entry.take(size + 1), &mut out)
        .map_err(|e| refused(format!("the entry {name:?} is broken: {e}")))?;
    if written != size {
        return Err(refused(format!(
            "the entry {name:?} is not the size it declares"
        )));
    }
    keep_mode(path, entry.unix_mode());
    Ok(())
}

#[cfg(unix)]
fn keep_mode(path: &Path, mode: Option<u32>) {
    use std::os::unix::fs::PermissionsExt;
    if let Some(mode) = mode {
        let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode & 0o755));
    }
}

#[cfg(not(unix))]
fn keep_mode(_path: &Path, _mode: Option<u32>) {}
