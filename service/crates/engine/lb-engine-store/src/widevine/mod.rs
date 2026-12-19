//! Google's Widevine CDM for the engines (plan §16.4). It is never shipped with Luzarix Browser: the service asks
//! Google's component update server for it the way Chromium's component updater does (the component's app id, a CRX3
//! package), checks the package against the SHA-256 the server names, and keeps it unpacked as
//! `<data>/components/WidevineCdm/<version>/`; [`place`] gives a host its own copy before the host starts.
//!
//! - [`omaha`]: the update check and its answer;
//! - [`crx`]: the zip inside a CRX3 package;
//! - [`place`]: the CDM in a host's folder.

mod crx;
mod omaha;
mod place;

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use sha2::{Digest, Sha256};

pub use place::{HOST_FOLDER, place};

use crate::error::{UpdateError, UpdateProblem};

/// Chromium's app id of the Widevine CDM component.
pub const APP_ID: &str = "oimompecagnajdejgnnjijobebaeigek";

/// Google's component update server.
pub const UPDATE_URL: &str = "https://update.googleapis.com/service/update2/json";

/// Most bytes of a CDM package.
pub const MAX_PACKAGE: usize = 64 << 20;

/// What the update check says about the computer, as Chrome's own check does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Requester {
    /// The Chrome version of the engine (`159.0.8154.58`).
    pub chrome_version: String,
    /// The OS build (`26200`).
    pub os_build: Option<String>,
}

/// An unpacked CDM.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Installed {
    /// Its version.
    pub version: String,
    /// Its folder.
    pub folder: PathBuf,
}

/// The service's CDM folder, `<data>/components/WidevineCdm`.
#[derive(Debug, Clone)]
pub struct WidevineStore {
    root: PathBuf,
}

fn network(what: &str, error: reqwest::Error) -> UpdateError {
    UpdateError::new(UpdateProblem::Network, format!("{what}: {error}"))
}

impl WidevineStore {
    /// The store in `root`.
    pub fn new(root: impl Into<PathBuf>) -> WidevineStore {
        WidevineStore { root: root.into() }
    }

    /// The newest whole CDM: a version folder whose `manifest.json` names that version.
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

    /// Whether the last successful check is older than `interval` (or there is no CDM yet).
    pub fn due(&self, interval: Duration) -> bool {
        let checked = std::fs::metadata(self.root.join("checked")).and_then(|m| m.modified());
        self.installed().is_none()
            || checked.map_or(true, |at| {
                SystemTime::now().duration_since(at).unwrap_or_default() >= interval
            })
    }

    /// Asks `url` (Google's server: [`UPDATE_URL`]) for a newer CDM and installs it; returns its version.
    pub async fn refresh(
        &self,
        url: &str,
        requester: &Requester,
    ) -> Result<Option<String>, UpdateError> {
        let client = reqwest::Client::builder()
            .user_agent(user_agent(&requester.chrome_version))
            .connect_timeout(Duration::from_secs(20))
            .timeout(Duration::from_secs(300))
            .build()
            .map_err(|e| network("the HTTP client", e))?;
        let installed = self.installed();
        let body = omaha::request(requester, installed.as_ref().map(|i| i.version.as_str()));
        let text = client
            .post(url)
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .body(body.to_string())
            .send()
            .await
            .and_then(|r| r.error_for_status())
            .map_err(|e| network("the Widevine update check", e))?
            .text()
            .await
            .map_err(|e| network("the Widevine update check", e))?;
        let fresh = match omaha::answer(&text)? {
            omaha::Answer::Current => None,
            omaha::Answer::Update(package) => {
                let bytes = fetch(&client, &package).await?;
                Some(self.install(&package.version, &bytes)?.version)
            }
        };
        self.mark_checked();
        Ok(fresh)
    }

    /// Unpacks the CRX3 `package` of `version` beside the others, then keeps only it.
    pub fn install(&self, version: &str, package: &[u8]) -> Result<Installed, UpdateError> {
        let io = |what: &'static str| move |e: std::io::Error| UpdateError::io(what, &e);
        if !omaha::plain_version(version) {
            return Err(UpdateError::new(
                UpdateProblem::Archive,
                "not a CDM version",
            ));
        }
        std::fs::create_dir_all(&self.root).map_err(io("the Widevine folder"))?;
        let archive = self.root.join(format!("{version}.zip.part"));
        let part = self.root.join(format!("{version}.part"));
        let _ = std::fs::remove_dir_all(&part);
        std::fs::write(&archive, crx::zip_of(package)?).map_err(io("the Widevine package"))?;
        std::fs::create_dir_all(&part).map_err(io("the Widevine folder"))?;
        let unpacked = crate::unpack::unpack(&archive, &part);
        let _ = std::fs::remove_file(&archive);
        unpacked?;
        if !names_version(&part, version) {
            let _ = std::fs::remove_dir_all(&part);
            return Err(UpdateError::new(
                UpdateProblem::Archive,
                "the Widevine package's manifest names another version",
            ));
        }
        let folder = self.root.join(version);
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::rename(&part, &folder).map_err(io("the Widevine folder"))?;
        self.remove_others(Some(version));
        Ok(Installed {
            version: version.to_string(),
            folder,
        })
    }

    /// Removes every CDM but `keep` (one a running host still holds stays until the next try).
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

    fn mark_checked(&self) {
        let _ = std::fs::write(self.root.join("checked"), b"");
    }
}

/// Chrome's reduced user agent of the engine's major version.
fn user_agent(chrome_version: &str) -> String {
    let major = chrome_version.split('.').next().unwrap_or("0");
    format!(
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/{major}.0.0.0 \
         Safari/537.36"
    )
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

async fn fetch(client: &reqwest::Client, package: &omaha::Package) -> Result<Vec<u8>, UpdateError> {
    let failed = |e| network("the Widevine download", e);
    let mut response = client
        .get(&package.url)
        .send()
        .await
        .and_then(|r| r.error_for_status())
        .map_err(failed)?;
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(failed)? {
        bytes.extend_from_slice(&chunk);
        if bytes.len() > MAX_PACKAGE {
            return Err(UpdateError::new(
                UpdateProblem::Hash,
                "the Widevine package is too large",
            ));
        }
    }
    if crate::download::hex(&Sha256::digest(&bytes)) != package.sha256 {
        return Err(UpdateError::new(
            UpdateProblem::Hash,
            "the SHA-256 of the Widevine package does not match the update server's",
        ));
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests;
