//! The release channel: `channel.json` lists manifest URLs (relative to it or absolute); each manifest must carry a
//! valid signature of a release key. The list itself is not signed.

use lb_formats::engine_manifest::{
    AssetKind, EngineAsset, EngineChannelIndex, EngineManifest, WithdrawnRelease,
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

/// Largest manifest or channel list, bytes.
pub const MAX_DOCUMENT: usize = 1 << 20;

/// A release channel with the keys trusted for it.
#[derive(Debug, Clone)]
pub struct ReleaseChannel {
    index: reqwest::Url,
    trusted: Vec<PublicKey>,
    pub(crate) client: reqwest::Client,
}

/// The manifests of a channel: accepted ones and why the others were refused.
#[derive(Debug, Clone, Default)]
pub struct ChannelReleases {
    /// Valid, trusted manifests.
    pub manifests: Vec<EngineManifest>,
    /// `url: reason` of refused manifests.
    pub refused: Vec<String>,
    /// Releases that were taken back.
    pub withdrawn: Vec<WithdrawnRelease>,
}

fn network(what: &str, error: impl std::fmt::Display) -> UpdateError {
    UpdateError::new(UpdateProblem::Network, format!("{what}: {error}"))
}

impl ReleaseChannel {
    /// A channel at `index_url` trusting `trusted` keys.
    pub fn new(index_url: &str, trusted: Vec<PublicKey>) -> Result<ReleaseChannel, UpdateError> {
        let index = reqwest::Url::parse(index_url).map_err(|e| network("the channel URL", e))?;
        let client = reqwest::Client::builder()
            .user_agent(concat!("lbd/", env!("CARGO_PKG_VERSION")))
            .connect_timeout(std::time::Duration::from_secs(20))
            .build()
            .map_err(|e| network("the HTTP client", e))?;
        Ok(ReleaseChannel {
            index,
            trusted,
            client,
        })
    }

    async fn document(&self, url: &reqwest::Url) -> Result<Value, UpdateError> {
        let response = self
            .client
            .get(url.clone())
            .send()
            .await
            .map_err(|e| network(url.as_str(), e))?;
        let response = response
            .error_for_status()
            .map_err(|e| network(url.as_str(), e))?;
        let bytes = response
            .bytes()
            .await
            .map_err(|e| network(url.as_str(), e))?;
        if bytes.len() > MAX_DOCUMENT {
            return Err(network(url.as_str(), "larger than 1 MiB"));
        }
        serde_json::from_slice(&bytes).map_err(|e| network(url.as_str(), e))
    }

    /// Reads the channel: every listed manifest, checked.
    pub async fn releases(&self) -> Result<ChannelReleases, UpdateError> {
        if self.trusted.is_empty() {
            return Err(UpdateError::new(
                UpdateProblem::NoChannel,
                "this build has no release key",
            ));
        }
        let index: EngineChannelIndex = serde_json::from_value(self.document(&self.index).await?)
            .map_err(|e| network("the channel list", e))?;
        let mut releases = ChannelReleases {
            withdrawn: index.withdrawn,
            ..ChannelReleases::default()
        };
        for entry in index.manifests.iter().take(MAX_MANIFESTS) {
            let url = self.index.join(entry).map_err(|e| network(entry, e))?;
            match self.checked(&url).await {
                Ok(manifest) => releases.manifests.push(manifest),
                Err(error) => releases.refused.push(format!("{url}: {error}")),
            }
        }
        releases
            .manifests
            .sort_by_key(|m| std::cmp::Reverse(engine_key(&m.version, Some(m.build))));
        Ok(releases)
    }

    async fn checked(&self, url: &reqwest::Url) -> Result<EngineManifest, UpdateError> {
        let document = self.document(url).await?;
        lb_signing::verify_trusted(&document, &self.trusted)
            .map_err(|e| UpdateError::new(UpdateProblem::Signature, e.to_string()))?;
        serde_json::from_value(document)
            .map_err(|e| UpdateError::new(UpdateProblem::Signature, e.to_string()))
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
