//! What was changed about a closed profile's extensions, kept in its data folder until its next start:
//! `Extension Packages/changes.json` and the files of every package to install in `Extension Packages/<id>/`. The
//! folder travels with the profile, so what it says is checked when it is read.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use lb_api::common::delivery::FilePath;
use lb_control::extensions::{ExtensionChanges, ExtensionPackage};
use lb_profile_schema::ProfileId;
use lb_profile_schema::start::ExtensionId;
use lb_store::atomic_write::write_atomic;
use serde::{Deserialize, Serialize};

use crate::error::{ExtensionError, ExtensionResult};
use crate::identity::{id_of, is_id, key_from_text, key_text, own_key};
use crate::library::Package;
use crate::tree::{MANIFEST, copy};

/// The folder inside `user-data`.
pub const FOLDER: &str = "Extension Packages";

const FILE: &str = "changes.json";

/// `changes.json`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Document {
    #[serde(default)]
    install: BTreeMap<ExtensionId, Waiting>,
    #[serde(default)]
    remove: BTreeSet<ExtensionId>,
    #[serde(default)]
    pin: BTreeSet<ExtensionId>,
    #[serde(default)]
    unpin: BTreeSet<ExtensionId>,
}

/// A package that waits for the profile's next start.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Waiting {
    /// Name.
    pub name: String,
    /// Version.
    pub version: String,
    /// Public key, base64.
    pub key: String,
    /// Signed by the Chrome Web Store.
    #[serde(default)]
    pub from_store: bool,
}

/// The waiting changes of one profile.
#[derive(Debug, Clone)]
pub struct Pending {
    folder: PathBuf,
    document: Document,
}

/// The id `package` has in `profile`.
pub fn id_in(profile: &ProfileId, package: &Package) -> ExtensionId {
    id_of(&key_in(profile, package))
}

fn key_in(profile: &ProfileId, package: &Package) -> Vec<u8> {
    let own = || own_key(profile, &package.name);
    package.key.clone().unwrap_or_else(own)
}

/// Copies `package` into the data folder of `profile` for the engine to take, and tells its id there.
pub fn lay(
    user_data: &Path,
    profile: &ProfileId,
    package: &Package,
) -> ExtensionResult<ExtensionPackage> {
    let key = key_in(profile, package);
    let id = id_of(&key);
    let folder = user_data.join(FOLDER).join(&id.0);
    discard(&folder)?;
    copy(&package.files, &folder)?;
    Ok(ExtensionPackage {
        id,
        key: key_text(&key),
        folder: FilePath(folder.to_string_lossy().into_owned()),
        from_store: package.from_store,
    })
}

/// Deletes a laid folder the engine did not take.
pub fn discard(folder: &Path) -> ExtensionResult<()> {
    match std::fs::remove_dir_all(folder) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            Err(ExtensionError::io("an old extension package", &e))
        }
        _ => Ok(()),
    }
}

/// Forgets every waiting change: the engine has done them.
pub fn clear(user_data: &Path) {
    let _ = std::fs::remove_dir_all(user_data.join(FOLDER));
}

impl Pending {
    /// Reads the changes waiting in `user_data`; what does not hold (a key of another id, missing files) is left out.
    pub fn of(user_data: &Path) -> Pending {
        let folder = user_data.join(FOLDER);
        let bytes = std::fs::read(folder.join(FILE)).unwrap_or_default();
        let mut document: Document = serde_json::from_slice(&bytes).unwrap_or_default();
        document.install.retain(|id, waiting| {
            let key = key_from_text(&waiting.key);
            key.is_some_and(|key| id_of(&key) == *id) && folder.join(&id.0).join(MANIFEST).is_file()
        });
        for ids in [&mut document.remove, &mut document.pin, &mut document.unpin] {
            ids.retain(|id| is_id(&id.0));
        }
        Pending { folder, document }
    }

    /// The packages that wait, by their id.
    pub fn packages(&self) -> impl Iterator<Item = (&ExtensionId, &Waiting)> {
        self.document.install.iter()
    }

    /// The files of a waiting package.
    pub fn files(&self, id: &ExtensionId) -> PathBuf {
        self.folder.join(&id.0)
    }

    /// Whether the installed extension `id` is to go.
    pub fn removed(&self, id: &ExtensionId) -> bool {
        self.document.remove.contains(id)
    }

    /// Where the button of `id` will be; None when that does not change.
    pub fn pinned(&self, id: &ExtensionId) -> Option<bool> {
        let on = self.document.pin.contains(id);
        (on || self.document.unpin.contains(id)).then_some(on)
    }

    /// Notes a laid package.
    pub fn install(&mut self, laid: &ExtensionPackage, package: &Package) {
        let waiting = Waiting {
            name: package.name.clone(),
            version: package.version.clone(),
            key: laid.key.clone(),
            from_store: laid.from_store,
        };
        self.document.install.insert(laid.id.clone(), waiting);
    }

    /// Notes a removal; `installed`: the profile has it, not only a waiting package of it.
    pub fn remove(&mut self, id: &ExtensionId, installed: bool) -> ExtensionResult<()> {
        self.document.install.remove(id);
        self.document.pin.remove(id);
        self.document.unpin.remove(id);
        if installed {
            self.document.remove.insert(id.clone());
        }
        discard(&self.files(id))
    }

    /// Notes the place of a button.
    pub fn pin(&mut self, id: &ExtensionId, pinned: bool) {
        self.document.pin.remove(id);
        self.document.unpin.remove(id);
        let place = if pinned {
            &mut self.document.pin
        } else {
            &mut self.document.unpin
        };
        place.insert(id.clone());
    }

    /// Writes the changes; without any the folder goes.
    pub fn save(&self) -> ExtensionResult<()> {
        if self.document == Document::default() {
            return discard(&self.folder);
        }
        let text = serde_json::to_vec_pretty(&self.document).unwrap_or_default();
        write_atomic(&self.folder.join(FILE), &text)
            .map_err(|e| ExtensionError::io("the extension changes", &e))
    }

    /// The changes as the engine takes them; None without any.
    pub fn changes(&self) -> Option<ExtensionChanges> {
        let document = &self.document;
        let install = document
            .install
            .iter()
            .map(|(id, waiting)| ExtensionPackage {
                id: id.clone(),
                key: waiting.key.clone(),
                folder: FilePath(self.files(id).to_string_lossy().into_owned()),
                from_store: waiting.from_store,
            });
        let changes = ExtensionChanges {
            remove: document.remove.iter().cloned().collect(),
            install: install.collect(),
            pin: document.pin.iter().cloned().collect(),
            unpin: document.unpin.iter().cloned().collect(),
        };
        (!changes.is_empty()).then_some(changes)
    }
}
