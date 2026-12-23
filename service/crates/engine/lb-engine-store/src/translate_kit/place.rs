//! TranslateKit in a host's own user data folder, where Chrome's installers look for it
//! (`on_device_translation::GetBinaryRelativeInstallDir` and `GetLanguagePackRelativeInstallDir`):
//! `<host>/TranslateKit/lib/<version>/` and `<host>/TranslateKit/models/<pair>/<version>/`. Packs the host is not
//! given any more are removed.

use std::io;
use std::path::Path;

use super::Models;
use crate::component;

/// The folder of TranslateKit inside a host's user data folder.
pub const HOST_FOLDER: &str = "TranslateKit";

/// Gives the host folder `host_data` the library and the packs of `models`, or takes them away (`None`). Returns
/// whether the host has the library.
pub fn place(models: Option<&Models>, host_data: &Path) -> io::Result<bool> {
    let root = host_data.join(HOST_FOLDER);
    let given = component::place(models.map(|m| &m.library), &root.join("lib"))?;
    let folder = root.join("models");
    let packs = models.map_or(&[][..], |m| m.packs.as_slice());
    for entry in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
        let name = entry.file_name();
        if !packs.iter().any(|(pack, _)| name == pack.folder) {
            match std::fs::remove_dir_all(entry.path()) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
                _ => {}
            }
        }
    }
    for (pack, installed) in packs {
        component::place(Some(installed), &folder.join(pack.folder))?;
    }
    Ok(given)
}

/// Gives a running host the parts of `models` it has no version of yet; what it already uses is left alone.
pub fn add(models: &Models, host_data: &Path) -> io::Result<()> {
    let root = host_data.join(HOST_FOLDER);
    let packs = models.packs.iter().map(|(pack, installed)| {
        let folder = root.join("models").join(pack.folder);
        (folder, installed)
    });
    for (folder, installed) in packs.chain([(root.join("lib"), &models.library)]) {
        let empty = std::fs::read_dir(&folder).map_or(true, |mut entries| entries.next().is_none());
        if empty {
            component::place(Some(installed), &folder)?;
        }
    }
    Ok(())
}
