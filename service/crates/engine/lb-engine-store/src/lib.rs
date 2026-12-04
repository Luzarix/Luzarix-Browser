//! Installed engine builds: `<data>/engines/<channel>-<version>/install.json` names the version, the channel and the
//! executable. `LB_ENGINE_EXECUTABLE` overrides the choice with one executable (development and tests).

#![forbid(unsafe_code)]

use std::path::{Path, PathBuf};

use lb_api::methods::engines::choice::{EngineAlias, EngineChoice};
use lb_api::methods::engines::info::EngineChannel;
use lb_profile_schema::EngineVersion;
use serde::{Deserialize, Serialize};

/// Environment variable with an engine executable that replaces every installed engine.
pub const EXECUTABLE_OVERRIDE: &str = "LB_ENGINE_EXECUTABLE";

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

    /// Every install, newest version first.
    pub fn installs(&self) -> Vec<EngineInstall> {
        let mut found: Vec<EngineInstall> = std::fs::read_dir(&self.root)
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
            .filter_map(|entry| read_install(&entry.path()))
            .collect();
        found.sort_by_key(|install| std::cmp::Reverse(install.version.parts().unwrap_or_default()));
        found
    }

    /// The engine a profile runs on.
    pub fn resolve(&self, choice: &EngineChoice) -> Result<EngineInstall, NoEngine> {
        if let Some(executable) = std::env::var_os(EXECUTABLE_OVERRIDE) {
            let version = EngineVersion(
                std::env::var("LB_ENGINE_VERSION").unwrap_or_else(|_| "0.0.0.0".into()),
            );
            return Ok(EngineInstall {
                version,
                channel: EngineChannel::Dev,
                executable: PathBuf::from(executable),
            });
        }
        let installs = self.installs();
        let found = match choice {
            EngineChoice::Alias(EngineAlias::Latest) => installs
                .into_iter()
                .find(|i| i.channel == EngineChannel::Release),
            EngineChoice::Alias(EngineAlias::Dev) => installs
                .into_iter()
                .find(|i| i.channel == EngineChannel::Dev),
            EngineChoice::Version(version) => installs.into_iter().find(|i| i.version == *version),
        };
        found.ok_or_else(|| NoEngine("no installed engine matches".into()))
    }

    /// Records an install folder (used by `engines.install`).
    pub fn register(&self, folder: &Path, install: &EngineInstall) -> std::io::Result<()> {
        std::fs::create_dir_all(folder)?;
        let text = serde_json::to_vec_pretty(install).unwrap_or_default();
        std::fs::write(folder.join("install.json"), text)
    }
}

fn read_install(folder: &Path) -> Option<EngineInstall> {
    let mut install: EngineInstall =
        serde_json::from_slice(&std::fs::read(folder.join("install.json")).ok()?).ok()?;
    if install.executable.is_relative() {
        install.executable = folder.join(&install.executable);
    }
    Some(install)
}
