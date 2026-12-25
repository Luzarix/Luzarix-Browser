//! A component of Google's component update server, fetched the way Chromium's component updater fetches it: the
//! update check of its app id ([`omaha`]), a CRX3 package ([`crx`]) checked against the SHA-256 the server names
//! ([`fetch`]), kept unpacked as `<root>/<version>/` (the newest whole version only); [`place`] gives a host its own
//! copy. Google's Widevine CDM ([`crate::widevine`]) and Chrome's on-device translation ([`crate::translate_kit`]) are
//! such components; none of them is ever shipped with Luzarix Browser.

mod crx;
mod fetch;
mod omaha;
mod place;
pub mod stamp;

use std::path::{Path, PathBuf};
use std::time::Duration;

pub use place::place;

use crate::error::{UpdateError, UpdateProblem};

/// Google's component update server.
pub const UPDATE_URL: &str = "https://update.googleapis.com/service/update2/json";

/// What the update check says about the computer, as Chrome's own check does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Requester {
    /// The Chrome version of the engine (`159.0.8154.58`).
    pub chrome_version: String,
    /// The OS build (`26200`).
    pub os_build: Option<String>,
}

/// An unpacked version of a component.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Installed {
    /// Its version.
    pub version: String,
    /// Its folder.
    pub folder: PathBuf,
}

/// A component of the update server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Component {
    /// Chromium's app id of the component.
    pub app_id: &'static str,
    /// Its name in messages (`Widevine`).
    pub name: String,
    /// Most bytes of its package.
    pub max_package: usize,
}

/// A package the update server named, as it came: its SHA-256 is the one the server said.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fetched {
    /// Its version.
    pub version: String,
    /// The CRX3 file.
    pub package: Vec<u8>,
}

/// Asks `url` (Google's server: [`UPDATE_URL`]) for a version of `component` after `have` and fetches it.
pub async fn newer(
    component: &Component,
    url: &str,
    requester: &Requester,
    have: Option<&str>,
) -> Result<Option<Fetched>, UpdateError> {
    let named = |e: UpdateError| e.about(&component.name);
    let client = fetch::client(requester).map_err(named)?;
    let body = omaha::request(component.app_id, requester, have);
    let text = fetch::check(&client, url, &body).await.map_err(named)?;
    match omaha::answer(&text).map_err(named)? {
        omaha::Answer::Current => Ok(None),
        omaha::Answer::Update(offer) => {
            let package = fetch::package(&client, &offer, component.max_package)
                .await
                .map_err(named)?;
            Ok(Some(Fetched {
                version: offer.version,
                package,
            }))
        }
    }
}

/// The service's folder of one component: one folder per version and the stamp of the last successful check.
#[derive(Debug, Clone)]
pub struct ComponentStore {
    root: PathBuf,
    component: Component,
}

impl ComponentStore {
    /// The store of `component` in `root`.
    pub fn new(root: impl Into<PathBuf>, component: Component) -> ComponentStore {
        ComponentStore {
            root: root.into(),
            component,
        }
    }

    /// Its folder.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The newest whole version: a version folder whose `manifest.json` names that version.
    pub fn installed(&self) -> Option<Installed> {
        let mut found: Vec<Installed> = std::fs::read_dir(&self.root)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|entry| {
                let version = entry.file_name().to_string_lossy().into_owned();
                let folder = entry.path();
                (omaha::plain_version(&version) && names_version(&folder, &version))
                    .then_some(Installed { version, folder })
            })
            .collect();
        found.sort_by_key(|i| numbers(&i.version));
        found.pop()
    }

    /// Whether the last successful check is older than `interval` (or nothing is installed yet).
    pub fn due(&self, interval: Duration) -> bool {
        self.installed().is_none() || stamp::older_than(&self.root, interval)
    }

    /// Asks `url` (Google's server: [`UPDATE_URL`]) for a newer version and installs it; returns its version.
    pub async fn refresh(
        &self,
        url: &str,
        requester: &Requester,
    ) -> Result<Option<String>, UpdateError> {
        let installed = self.installed();
        let have = installed.as_ref().map(|i| i.version.as_str());
        let fresh = match newer(&self.component, url, requester, have).await? {
            None => None,
            Some(fetched) => Some(self.install(&fetched.version, &fetched.package)?.version),
        };
        self.mark_checked();
        Ok(fresh)
    }

    /// Unpacks the CRX3 `package` of `version` beside the others, then keeps only it.
    pub fn install(&self, version: &str, package: &[u8]) -> Result<Installed, UpdateError> {
        self.unpack(version, package)
            .map_err(|e| e.about(&self.component.name))
    }

    fn unpack(&self, version: &str, package: &[u8]) -> Result<Installed, UpdateError> {
        let io = |what: &'static str| move |e: std::io::Error| UpdateError::io(what, &e);
        if !omaha::plain_version(version) {
            return Err(UpdateError::new(UpdateProblem::Archive, "not a version"));
        }
        std::fs::create_dir_all(&self.root).map_err(io("the folder"))?;
        let archive = self.root.join(format!("{version}.zip.part"));
        let part = self.root.join(format!("{version}.part"));
        let _ = std::fs::remove_dir_all(&part);
        std::fs::write(&archive, crx::zip_of(package)?).map_err(io("the package"))?;
        std::fs::create_dir_all(&part).map_err(io("the folder"))?;
        let unpacked = crate::unpack::unpack(&archive, &part);
        let _ = std::fs::remove_file(&archive);
        unpacked?;
        if !names_version(&part, version) {
            let _ = std::fs::remove_dir_all(&part);
            return Err(UpdateError::new(
                UpdateProblem::Archive,
                "the package's manifest names another version",
            ));
        }
        let folder = self.root.join(version);
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::rename(&part, &folder).map_err(io("the folder"))?;
        self.remove_others(Some(version));
        Ok(Installed {
            version: version.to_string(),
            folder,
        })
    }

    /// Removes every version but `keep` (one a running host still holds stays until the next try).
    pub fn remove_others(&self, keep: Option<&str>) {
        for entry in std::fs::read_dir(&self.root)
            .into_iter()
            .flatten()
            .flatten()
        {
            let name = entry.file_name().to_string_lossy().into_owned();
            if entry.path().is_dir() && Some(name.as_str()) != keep {
                let _ = std::fs::remove_dir_all(entry.path());
            }
        }
    }

    /// Removes the whole folder, the stamp included.
    pub fn remove(&self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }

    pub(crate) fn mark_checked(&self) {
        stamp::mark(&self.root);
    }
}

fn numbers(version: &str) -> Vec<u32> {
    version.split('.').map(|p| p.parse().unwrap_or(0)).collect()
}

fn names_version(folder: &Path, version: &str) -> bool {
    std::fs::read(folder.join("manifest.json"))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok())
        .is_some_and(|manifest| manifest["version"] == version)
}

#[cfg(test)]
pub(crate) mod test_server;

#[cfg(test)]
mod tests;
