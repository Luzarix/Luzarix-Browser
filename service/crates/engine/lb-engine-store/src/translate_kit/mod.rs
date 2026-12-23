//! Chrome's on-device translation (`Translator`) for the engines. Google's TranslateKit library and its language packs
//! are components of Google's update server that Chrome downloads when a page first asks for a translator; the
//! engine has no component updater, so the service fetches them as [`component`](crate::component)s and keeps them
//! as `<data>/components/TranslateKit/lib/<version>/` and `.../models/<pair>/<version>/`. [`place`] gives a host the
//! same layout in its own folder, where Chrome's TranslateKit installers register them when a page asks.
//!
//! - [`packs`]: Chromium's table of language packs and how a language tag finds its pack;
//! - [`place`]: the library and the packs in a host's folder.

mod packs;
mod place;

use std::path::PathBuf;

pub use packs::{ALWAYS, PACKS, Pack, by_folder, pack_of, wanted};
pub use place::{HOST_FOLDER, add, place};

use crate::component::{Component, ComponentStore, Installed};

/// Chromium's app id of the TranslateKit library (`kTranslateKitPublicKeySHA256`).
pub const LIBRARY_APP_ID: &str = "lbimbicckdokpoicboneldipejkhjgdg";

/// Most bytes of a library or pack package (the largest pack of Chromium 159 has 61 MB).
pub const MAX_PACKAGE: usize = 128 << 20;

/// The installed library and the packs installed beside it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Models {
    /// The TranslateKit library.
    pub library: Installed,
    /// Installed packs, by folder name.
    pub packs: Vec<(&'static Pack, Installed)>,
}

/// The service's TranslateKit folder, `<data>/components/TranslateKit`.
#[derive(Debug, Clone)]
pub struct TranslateKitStore {
    root: PathBuf,
}

impl TranslateKitStore {
    /// The store in `root`.
    pub fn new(root: impl Into<PathBuf>) -> TranslateKitStore {
        TranslateKitStore { root: root.into() }
    }

    /// The library's store, `lib/`.
    pub fn library(&self) -> ComponentStore {
        let component = Component {
            app_id: LIBRARY_APP_ID,
            name: "TranslateKit".into(),
            max_package: MAX_PACKAGE,
        };
        ComponentStore::new(self.root.join("lib"), component)
    }

    /// The store of `pack`, `models/<pair>/`.
    pub fn pack(&self, pack: &Pack) -> ComponentStore {
        let component = Component {
            app_id: pack.app_id,
            name: format!("TranslateKit language pack {}", pack.folder),
            max_package: MAX_PACKAGE,
        };
        ComponentStore::new(self.root.join("models").join(pack.folder), component)
    }

    /// The installed packs, by folder name.
    pub fn packs(&self) -> Vec<(&'static Pack, Installed)> {
        let mut found: Vec<(&'static Pack, Installed)> = PACKS
            .iter()
            .filter_map(|pack| Some((pack, self.pack(pack).installed()?)))
            .collect();
        found.sort_by_key(|(pack, _)| pack.folder);
        found
    }

    /// The library and the packs, or none before the library is installed (packs are of no use without it).
    pub fn installed(&self) -> Option<Models> {
        Some(Models {
            library: self.library().installed()?,
            packs: self.packs(),
        })
    }

    /// Removes every pack but `keep` (a folder a running host still holds stays until the next try).
    pub fn keep_packs(&self, keep: &[&Pack]) {
        let models = self.root.join("models");
        for entry in std::fs::read_dir(&models).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if !keep.iter().any(|pack| pack.folder == name) {
                let _ = std::fs::remove_dir_all(entry.path());
            }
        }
    }

    /// Removes the library and every pack.
    pub fn remove(&self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

#[cfg(test)]
mod tests;
