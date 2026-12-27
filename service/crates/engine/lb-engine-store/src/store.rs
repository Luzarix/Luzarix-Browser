//! Installed engines: one folder per build with `install.json`; nothing is ever unpacked over an installed build.

use std::path::{Path, PathBuf};

use lb_api::methods::engines::choice::{EngineAlias, EngineChoice};
use lb_api::methods::engines::info::EngineChannel;
use lb_formats::engine_manifest::ReleasePace;
use lb_profile_schema::{EngineVersion, Timestamp};
use serde::{Deserialize, Serialize};

use crate::versions::engine_key;
use crate::withdrawn::entry;

/// A public key, 32 bytes.
pub type PublicKey = [u8; 32];

/// Environment variable with an engine executable that replaces every installed engine.
pub const EXECUTABLE_OVERRIDE: &str = "LB_ENGINE_EXECUTABLE";

/// The engine executable inside a build folder (upstream names until the branding patch renames them).
pub const ENGINE_EXECUTABLE: &str = if cfg!(windows) {
    "chrome.exe"
} else {
    "Chromium.app/Contents/MacOS/Chromium"
};

/// One installed engine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EngineInstall {
    /// Chromium version.
    pub version: EngineVersion,
    /// Release or development build.
    pub channel: EngineChannel,
    /// The executable, absolute or relative to the install folder.
    pub executable: PathBuf,
    /// Luzarix build number of a release.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub build: Option<u32>,
    /// When it was installed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub installed_at: Option<Timestamp>,
    /// When the release was published; its share of the profiles grows from then on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub released_at: Option<Timestamp>,
    /// How fast the release reaches the profiles.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pace: Option<ReleasePace>,
    /// The install folder (not stored).
    #[serde(skip)]
    pub folder: PathBuf,
}

/// Whether the service picks the engines itself: no single executable for every profile is named.
pub fn engines_managed() -> bool {
    std::env::var_os(EXECUTABLE_OVERRIDE).is_none()
}

/// Why no engine can run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoEngine(pub String);

/// The installed engines of a data folder.
#[derive(Debug, Clone)]
pub struct EngineStore {
    root: PathBuf,
}

impl EngineStore {
    /// The engines of `<data>/engines`.
    pub fn new(root: impl Into<PathBuf>) -> EngineStore {
        EngineStore { root: root.into() }
    }

    /// The engines folder.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Every install, newest first (development builds after releases of the same version).
    pub fn installs(&self) -> Vec<EngineInstall> {
        let mut found: Vec<EngineInstall> = std::fs::read_dir(&self.root)
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
            .filter(|entry| !entry.file_name().to_string_lossy().starts_with('.'))
            .filter_map(|entry| read_install(&entry.path()))
            .collect();
        found.sort_by_key(|i| {
            std::cmp::Reverse((
                engine_key(&i.version, i.build),
                i.channel == EngineChannel::Release,
            ))
        });
        found
    }

    /// The newest installed release.
    pub fn newest_release(&self) -> Option<EngineInstall> {
        self.installs()
            .into_iter()
            .find(|i| i.channel == EngineChannel::Release)
    }

    /// The engine `choice` names. For `latest` that is the newest release: which one a profile runs on is decided by
    /// [`crate::rollout::Rollout::choose`]. A build that was taken back comes only when there is no other.
    pub fn resolve(&self, choice: &EngineChoice) -> Result<EngineInstall, NoEngine> {
        if let Some(executable) = std::env::var_os(EXECUTABLE_OVERRIDE) {
            let version = EngineVersion(
                std::env::var("LB_ENGINE_VERSION").unwrap_or_else(|_| "0.0.0.0".into()),
            );
            return Ok(EngineInstall {
                version,
                channel: EngineChannel::Dev,
                executable: PathBuf::from(executable),
                build: None,
                installed_at: None,
                released_at: None,
                pace: None,
                folder: PathBuf::new(),
            });
        }
        let named = |install: &EngineInstall| match choice {
            EngineChoice::Alias(EngineAlias::Latest) => install.channel == EngineChannel::Release,
            EngineChoice::Alias(EngineAlias::Dev) => install.channel == EngineChannel::Dev,
            EngineChoice::Version(version) => install.version == *version,
        };
        let withdrawn = self.withdrawn();
        let found = self
            .installs()
            .into_iter()
            .filter(named)
            .min_by_key(|install| entry(&withdrawn, &install.version, install.build).is_some());
        found.ok_or_else(|| NoEngine(no_engine_text(choice)))
    }

    /// Writes `install.json` into `folder`.
    pub fn register(&self, folder: &Path, install: &EngineInstall) -> std::io::Result<()> {
        std::fs::create_dir_all(folder)?;
        let text = serde_json::to_vec_pretty(install).unwrap_or_default();
        std::fs::write(folder.join("install.json"), text)
    }

    /// The folder name of a build.
    pub fn folder_for(
        &self,
        channel: EngineChannel,
        version: &EngineVersion,
        build: Option<u32>,
    ) -> PathBuf {
        let name = match (channel, build) {
            (EngineChannel::Dev, _) => "dev".to_string(),
            (EngineChannel::Release, Some(build)) => format!("release-{}-lb{build}", version.0),
            (EngineChannel::Release, None) => format!("release-{}", version.0),
        };
        self.root.join(name)
    }
}

fn no_engine_text(choice: &EngineChoice) -> String {
    match choice {
        EngineChoice::Alias(EngineAlias::Latest) => {
            "no engine release is installed (engines.install)".into()
        }
        EngineChoice::Alias(EngineAlias::Dev) => {
            "no development build is installed (engines.install dev_path)".into()
        }
        EngineChoice::Version(version) => format!("engine {} is not installed", version.0),
    }
}

fn read_install(folder: &Path) -> Option<EngineInstall> {
    let mut install: EngineInstall =
        serde_json::from_slice(&std::fs::read(folder.join("install.json")).ok()?).ok()?;
    if install.executable.is_relative() {
        install.executable = folder.join(&install.executable);
    }
    install.folder = folder.to_path_buf();
    Some(install)
}

/// Bytes of the files under `folder`.
pub fn folder_size(folder: &Path) -> u64 {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return 0;
    };
    entries
        .filter_map(Result::ok)
        .map(|entry| match entry.file_type() {
            Ok(kind) if kind.is_dir() => folder_size(&entry.path()),
            Ok(_) => entry.metadata().map(|m| m.len()).unwrap_or(0),
            Err(_) => 0,
        })
        .sum()
}
