//! Unpacks a zip: the content of a `.crx` or a file of its own, also one that holds the extension in a single folder
//! (as archives of source repositories do).

use std::io::{Read, Seek};
use std::path::Path;

use zip::ZipArchive;

use crate::error::{ExtensionError, ExtensionProblem, ExtensionResult};
use crate::tree::{MANIFEST, MAX_FILES, Writer, litter};

fn broken(message: impl std::fmt::Display) -> ExtensionError {
    ExtensionError::new(
        ExtensionProblem::Archive,
        format!("the archive is broken: {message}"),
    )
}

/// Unpacks `archive` into the empty folder `target`.
pub fn unpack(archive: impl Read + Seek, target: &Path) -> ExtensionResult<()> {
    let mut zip = ZipArchive::new(archive).map_err(broken)?;
    // Folders are entries too, so there may be more entries than files; still, a bound before any work.
    if zip.len() > MAX_FILES * 4 {
        return Err(ExtensionError::new(
            ExtensionProblem::Limits,
            "the archive has too many entries",
        ));
    }
    let top = top_folder(&zip)?;
    let mut writer = Writer::into(target);
    for index in 0..zip.len() {
        let mut entry = zip.by_index(index).map_err(broken)?;
        let name = entry.name().map_err(broken)?.into_owned();
        if entry.is_symlink() {
            return Err(ExtensionError::new(
                ExtensionProblem::Entry,
                format!("{name} is a link"),
            ));
        }
        if entry.is_dir() || litter(&name) {
            continue;
        }
        let path = name.strip_prefix(top.as_str()).unwrap_or(&name).to_string();
        let size = entry.size();
        writer.write(&path, size, &mut entry)?;
    }
    Ok(())
}

/// `name/` when the whole extension is in the folder `name`, otherwise empty.
fn top_folder<R>(zip: &ZipArchive<R>) -> ExtensionResult<String>
where
    R: Read + Seek,
{
    let mut names = Vec::new();
    for name in zip.file_names() {
        let name = name.map_err(broken)?;
        if !litter(&name) {
            names.push(name.into_owned());
        }
    }
    if names.iter().any(|name| name == MANIFEST) {
        return Ok(String::new());
    }
    let first = names.first().and_then(|name| name.split_once('/'));
    let Some((folder, _)) = first else {
        return Ok(String::new());
    };
    let folder = format!("{folder}/");
    let manifest = format!("{folder}{MANIFEST}");
    let whole = names.iter().all(|name| name.starts_with(&folder)) && names.contains(&manifest);
    Ok(if whole { folder } else { String::new() })
}
