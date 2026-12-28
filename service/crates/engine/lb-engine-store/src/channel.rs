//! The release channel: `updates.json` holds the manifests of the engine releases (its member `engine`); each must carry
//! a valid signature of a release key. The document itself is not signed.

use lb_formats::engine_manifest::{
    AssetKind, EngineAsset, EngineManifest, ReleaseUpdates, WithdrawnRelease,
};
use lb_profile_schema::EngineVersion;
use lb_profile_schema::device::os::{CpuArch, OsName};
use serde_json::Value;

use crate::error::{UpdateError, UpdateProblem};
use crate::rollout::{EVERYBODY, Rollout};
use crate::store::PublicKey;
use crate::versions::{engine_key, older, service_allows};
use crate::withdrawn::entry;

/// Most manifests read from one channel.
pub const MAX_MANIFESTS: usize = 64;

/// Largest `updates.json`, bytes.
pub const MAX_DOCUMENT: usize = 1 << 20;

/// A release channel with the keys trusted for it.
#[derive(Debug, Clone)]
pub struct ReleaseChannel {
    updates: reqwest::Url,
    trusted: Vec<PublicKey>,
    pub(crate) client: reqwest::Client,
}

/// The manifests of a channel: accepted ones and why the others were refused.
#[derive(Debug, Clone, Default)]
pub struct ChannelReleases {
    /// Valid, trusted manifests.
    pub manifests: Vec<EngineManifest>,
    /// `engine <version>-lb<build>: reason` of refused manifests.
    pub refused: Vec<String>,
    /// Releases that were taken back.
    pub withdrawn: Vec<WithdrawnRelease>,
}

fn network(what: &str, error: impl std::fmt::Display) -> UpdateError {
    UpdateError::new(UpdateProblem::Network, format!("{what}: {error}"))
}

/// What a manifest calls itself, for the message that refuses it.
fn name_of(document: &Value) -> String {
    let version = document["version"].as_str().unwrap_or("?");
    format!("engine {version}-lb{}", document["build"])
}

fn checked(document: Value, trusted: &[PublicKey]) -> Result<EngineManifest, UpdateError> {
    lb_signing::verify_trusted(&document, trusted)
        .map_err(|e| UpdateError::new(UpdateProblem::Signature, e.to_string()))?;
    serde_json::from_value(document)
        .map_err(|e| UpdateError::new(UpdateProblem::Signature, e.to_string()))
}

/// The manifests of a list that a trusted key signed, newest first, and why the others were refused.
fn releases_of(updates: ReleaseUpdates, trusted: &[PublicKey]) -> ChannelReleases {
    let mut releases = ChannelReleases {
        withdrawn: updates.engine.withdrawn,
        ..ChannelReleases::default()
    };
    for document in updates.engine.manifests.into_iter().take(MAX_MANIFESTS) {
        let name = name_of(&document);
        match checked(document, trusted) {
            Ok(manifest) => releases.manifests.push(manifest),
            Err(error) => releases.refused.push(format!("{name}: {error}")),
        }
    }
    releases
        .manifests
        .sort_by_key(|m| std::cmp::Reverse(engine_key(&m.version, Some(m.build))));
    releases
}

impl ReleaseChannel {
    /// The channel whose `updates.json` is at `url`, trusting `trusted` keys.
    pub fn new(url: &str, trusted: Vec<PublicKey>) -> Result<ReleaseChannel, UpdateError> {
        let updates = reqwest::Url::parse(url).map_err(|e| network("the channel URL", e))?;
        let client = reqwest::Client::builder()
            .user_agent(concat!("lbd/", env!("CARGO_PKG_VERSION")))
            .connect_timeout(std::time::Duration::from_secs(20))
            .build()
            .map_err(|e| network("the HTTP client", e))?;
        Ok(ReleaseChannel {
            updates,
            trusted,
            client,
        })
    }

    async fn document(&self) -> Result<ReleaseUpdates, UpdateError> {
        let failed = |error: reqwest::Error| network(self.updates.as_str(), error);
        let request = self.client.get(self.updates.clone());
        let response = request.send().await.map_err(failed)?;
        let response = response.error_for_status().map_err(failed)?;
        let bytes = response.bytes().await.map_err(failed)?;
        if bytes.len() > MAX_DOCUMENT {
            return Err(network(self.updates.as_str(), "larger than 1 MiB"));
        }
        serde_json::from_slice(&bytes).map_err(|e| network(self.updates.as_str(), e))
    }

    /// Reads the channel: every listed manifest, checked.
    pub async fn releases(&self) -> Result<ChannelReleases, UpdateError> {
        if self.trusted.is_empty() {
            return Err(UpdateError::new(
                UpdateProblem::NoChannel,
                "this build has no release key",
            ));
        }
        Ok(releases_of(self.document().await?, &self.trusted))
    }
}

/// The OS and architecture of this computer.
pub fn host_platform() -> (OsName, CpuArch) {
    let os = if cfg!(target_os = "macos") {
        OsName::Macos
    } else {
        OsName::Windows
    };
    let arch = if cfg!(target_arch = "aarch64") {
        CpuArch::Arm64
    } else {
        CpuArch::X86_64
    };
    (os, arch)
}

/// The engine asset of a manifest for this computer.
pub fn engine_asset(manifest: &EngineManifest) -> Option<&EngineAsset> {
    let (os, arch) = host_platform();
    manifest
        .assets
        .iter()
        .find(|a| a.kind == AssetKind::Engine && a.os == os && a.arch == arch)
}

/// The releases this service may install, newest first; one that was taken back never.
fn installable<'a>(
    releases: &'a ChannelReleases,
    service_version: &str,
) -> impl Iterator<Item = &'a EngineManifest> {
    releases.manifests.iter().filter(move |m| {
        service_allows(service_version, &m.min_service)
            && engine_asset(m).is_some()
            && entry(&releases.withdrawn, &m.version, Some(m.build)).is_none()
    })
}

/// The newest release this service may install (or the newest build of the given version).
pub fn choose<'a>(
    releases: &'a ChannelReleases,
    service_version: &str,
    version: Option<&EngineVersion>,
) -> Option<&'a EngineManifest> {
    installable(releases, service_version).find(|m| version.is_none_or(|v| m.version == *v))
}

/// The first release of a computer: every profile will run on it, so the newest one that has reached every profile, and
/// that a profile which `used` an engine may take. While there is none, the newest one.
pub fn choose_first<'a>(
    releases: &'a ChannelReleases,
    service_version: &str,
    rollout: &Rollout,
    used: Option<&EngineVersion>,
) -> Option<&'a EngineManifest> {
    installable(releases, service_version)
        .filter(|m| used.is_none_or(|used| !older(&m.version, used)))
        .find(|m| rollout.share(Some(m.released_at), m.pace) == EVERYBODY)
        .or_else(|| choose(releases, service_version, None))
}

#[cfg(test)]
mod tests;
