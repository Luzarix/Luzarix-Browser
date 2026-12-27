//! Checks of a manifest from someone else's hands, before any entry is read: limits, paths, classes of the file map,
//! the required entries of every profile.

use std::collections::{BTreeSet, HashMap};

use lb_formats::file_map::{FileClass, FileMap, TransferPart};
use lb_formats::transfer_manifest::{ContentEntry, TransferManifest};
use lb_profile_schema::ProfileId;

use crate::error::{TransferError, TransferResult};
use crate::limits::{MAX_DOCUMENT, MAX_ENTRIES, MAX_ENTRY, MAX_PROFILES, ratio_limit};
use crate::paths::{EntryKind, parse};

fn refused(message: impl Into<String>) -> TransferError {
    TransferError::rejected(message)
}

/// The manifest's entries by archive path.
pub type Contents<'a> = HashMap<&'a str, &'a ContentEntry>;

/// Checks `manifest` for a file of `file_size` bytes against `map`.
pub fn check<'a>(
    manifest: &'a TransferManifest,
    file_size: u64,
    map: &FileMap,
) -> TransferResult<Contents<'a>> {
    if manifest.profiles.is_empty() || manifest.profiles.len() > MAX_PROFILES {
        return Err(refused("the file must hold 1 to 1000 profiles"));
    }
    if manifest.contents.len() > MAX_ENTRIES {
        return Err(refused("the file has too many entries"));
    }
    let total = manifest.contents.iter().try_fold(0u64, |sum, e| {
        (e.size <= MAX_ENTRY)
            .then(|| sum.saturating_add(e.size))
            .ok_or_else(|| refused(format!("{} is too large", e.path)))
    })?;
    if total > ratio_limit(file_size) {
        return Err(refused(
            "the file unpacks to far more than its size (a decompression bomb?)",
        ));
    }
    let listed: BTreeSet<ProfileId> = manifest.profiles.iter().map(|p| p.id).collect();
    if listed.len() != manifest.profiles.len() {
        return Err(refused("a profile is listed twice"));
    }
    let mut contents = Contents::new();
    for content in &manifest.contents {
        check_entry(content, &listed, &manifest.include.caches, map)?;
        if contents.insert(content.path.as_str(), content).is_some() {
            return Err(refused(format!("{} is listed twice", content.path)));
        }
    }
    for id in &listed {
        for kind in [EntryKind::Passport, EntryKind::State, EntryKind::Key] {
            let path = crate::paths::archive_path(id, &kind);
            if !contents.contains_key(path.as_str()) {
                return Err(refused(format!("{path} is missing")));
            }
        }
    }
    Ok(contents)
}

fn check_entry(
    content: &ContentEntry,
    listed: &BTreeSet<ProfileId>,
    caches: &bool,
    map: &FileMap,
) -> TransferResult<()> {
    let Some((id, kind)) = parse(&content.path) else {
        return Err(refused(format!(
            "{:?} is not an allowed path",
            content.path
        )));
    };
    if !listed.contains(&id) {
        return Err(refused(format!(
            "{} belongs to a profile the manifest does not list",
            content.path
        )));
    }
    let (part, size_ok) = match &kind {
        EntryKind::Passport | EntryKind::GpuSet => {
            (TransferPart::Passport, content.size <= MAX_DOCUMENT)
        }
        EntryKind::State => (TransferPart::State, content.size <= MAX_DOCUMENT),
        EntryKind::Key => (TransferPart::Key, content.size == 32),
        EntryKind::Proxy => (TransferPart::Proxy, content.size <= MAX_DOCUMENT),
        EntryKind::Data(relative) => return check_data(content, relative, *caches, map),
    };
    if content.part != part || content.class != FileClass::Data || !size_ok {
        return Err(refused(format!("{} does not match its kind", content.path)));
    }
    Ok(())
}

fn check_data(
    content: &ContentEntry,
    relative: &str,
    caches: bool,
    map: &FileMap,
) -> TransferResult<()> {
    let Some(rule) = crate::file_map::classify(map, relative) else {
        return Err(refused(format!(
            "{} is not a file of the profile file map",
            content.path
        )));
    };
    let allowed = match rule.class {
        FileClass::Data => true,
        FileClass::Cache => caches,
        FileClass::Local => false,
    };
    if !allowed || rule.class != content.class || rule.part != content.part {
        return Err(refused(format!(
            "{} is not transferable as {:?}",
            content.path, content.class
        )));
    }
    if relative.ends_with(".exe")
        || relative.ends_with(".dll")
        || relative.ends_with(".bat")
        || relative.ends_with(".cmd")
    {
        return Err(refused(format!("{} is an executable", content.path)));
    }
    Ok(())
}
