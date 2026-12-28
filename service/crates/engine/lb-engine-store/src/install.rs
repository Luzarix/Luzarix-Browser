//! Putting a build in place: a release unpacked into a staging folder and renamed, a development build registered
//! where it was built; removing builds that nobody needs any more.

use std::collections::HashSet;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use lb_api::methods::engines::info::EngineChannel;
use lb_formats::engine_manifest::EngineManifest;
use lb_profile_schema::{EngineVersion, Timestamp};

use crate::channel::{ReleaseChannel, engine_asset};
use crate::download::download;
use crate::error::{UpdateError, UpdateProblem};
use crate::rollout::Rollout;
use crate::store::{ENGINE_EXECUTABLE, EngineInstall, EngineStore};
use crate::unpack::{Unpacked, unpack_told};

fn now() -> Timestamp {
    Timestamp(
        time::OffsetDateTime::now_utc()
            .replace_nanosecond(0)
            .unwrap_or(time::OffsetDateTime::UNIX_EPOCH),
    )
}

/// What an installation is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallStep {
    /// The archive arrives.
    Download,
    /// Its files are written.
    Unpack,
}

/// How often somebody hears how far the files are written.
const TELL_EVERY: Duration = Duration::from_millis(250);

/// Unpacks on a thread of its own and tells how far it is meanwhile.
async fn unpack_beside(
    archive: &Path,
    staging: &Path,
    mut told: impl FnMut(u64, Option<u64>),
) -> Result<u64, UpdateError> {
    let unpacked = Arc::new(Unpacked::default());
    let mut work = {
        let (archive, staging) = (archive.to_path_buf(), staging.to_path_buf());
        let unpacked = unpacked.clone();
        tokio::task::spawn_blocking(move || unpack_told(&archive, &staging, &unpacked))
    };
    loop {
        let (done, total) = unpacked.so_far();
        told(done, total);
        if let Ok(ended) = tokio::time::timeout(TELL_EVERY, &mut work).await {
            return ended.map_err(|e| UpdateError::new(UpdateProblem::Io, e.to_string()))?;
        }
    }
}

impl EngineStore {
    /// Downloads, checks and installs the release of `manifest`; an installed build is returned as it is. `progress(step,
    /// done, total)` counts the bytes of each step.
    pub async fn install_release(
        &self,
        channel: &ReleaseChannel,
        manifest: &EngineManifest,
        mut progress: impl FnMut(InstallStep, u64, Option<u64>),
        stop: impl Future<Output = ()>,
    ) -> Result<EngineInstall, UpdateError> {
        let folder = self.folder_for(
            EngineChannel::Release,
            &manifest.version,
            Some(manifest.build),
        );
        if let Some(installed) = self.installs().into_iter().find(|i| i.folder == folder) {
            return Ok(installed);
        }
        let asset = engine_asset(manifest).ok_or_else(|| {
            UpdateError::new(
                UpdateProblem::NotFound,
                "the release has no engine for this computer",
            )
        })?;
        let downloads = self.root().join(".downloads");
        let received = |done, total| progress(InstallStep::Download, done, total);
        let archive = download(channel, asset, &downloads, received, stop).await?;
        let staging = self.root().join(format!(
            ".staging-{}-lb{}",
            manifest.version.0, manifest.build
        ));
        let _ = std::fs::remove_dir_all(&staging);
        let written = |done, total| progress(InstallStep::Unpack, done, total);
        let unpacked = unpack_beside(&archive, &staging, written).await;
        let _ = std::fs::remove_file(&archive);
        if let Err(error) = unpacked.and_then(|_| self.finish(manifest, &staging, &folder)) {
            let _ = std::fs::remove_dir_all(&staging);
            return Err(error);
        }
        self.installs()
            .into_iter()
            .find(|i| i.folder == folder)
            .ok_or_else(|| UpdateError::new(UpdateProblem::Io, "the install vanished"))
    }

    fn finish(
        &self,
        manifest: &EngineManifest,
        staging: &Path,
        folder: &Path,
    ) -> Result<(), UpdateError> {
        if !staging.join(ENGINE_EXECUTABLE).is_file() {
            return Err(UpdateError::new(
                UpdateProblem::Archive,
                format!("the archive has no {ENGINE_EXECUTABLE}"),
            ));
        }
        let install = EngineInstall {
            version: manifest.version.clone(),
            channel: EngineChannel::Release,
            executable: ENGINE_EXECUTABLE.into(),
            build: Some(manifest.build),
            installed_at: Some(now()),
            released_at: Some(manifest.released_at),
            pace: Some(manifest.pace),
            folder: folder.to_path_buf(),
        };
        self.register(staging, &install)
            .map_err(|e| UpdateError::io("install.json", &e))?;
        std::fs::rename(staging, folder).map_err(|e| UpdateError::io("the engine folder", &e))
    }

    /// Registers the development build in `build_dir` (replacing the previous one); its version comes from the
    /// `<version>.manifest` file a Windows build writes next to the executable.
    pub fn install_dev(&self, build_dir: &Path) -> Result<EngineInstall, UpdateError> {
        let executable = build_dir.join(ENGINE_EXECUTABLE);
        if !executable.is_file() {
            return Err(UpdateError::new(
                UpdateProblem::NotFound,
                format!("{} has no {ENGINE_EXECUTABLE}", build_dir.display()),
            ));
        }
        let version = dev_version(build_dir).ok_or_else(|| {
            UpdateError::new(
                UpdateProblem::NotFound,
                "the build folder has no <version>.manifest",
            )
        })?;
        let install = EngineInstall {
            version,
            channel: EngineChannel::Dev,
            executable,
            build: None,
            installed_at: Some(now()),
            released_at: None,
            pace: None,
            folder: self.folder_for(EngineChannel::Dev, &EngineVersion(String::new()), None),
        };
        self.register(&install.folder, &install)
            .map_err(|e| UpdateError::io("install.json", &e))?;
        Ok(install)
    }

    /// Removes the installs of `version` in `channel`; returns how many.
    pub fn remove(
        &self,
        version: &EngineVersion,
        channel: EngineChannel,
    ) -> Result<usize, UpdateError> {
        let doomed: Vec<EngineInstall> = self
            .installs()
            .into_iter()
            .filter(|i| i.version == *version && i.channel == channel)
            .collect();
        if doomed.is_empty() {
            return Err(UpdateError::new(
                UpdateProblem::NotFound,
                format!("engine {} is not installed", version.0),
            ));
        }
        for install in &doomed {
            remove_folder(self.root(), install)?;
        }
        Ok(doomed.len())
    }

    /// Removes the releases no profile may need any more ([`Rollout::kept`]) and no running one uses; returns them.
    pub fn prune(&self, rollout: &Rollout, in_use: &HashSet<EngineVersion>) -> Vec<EngineVersion> {
        let installs = self.installs();
        let kept = rollout.kept(&installs);
        installs
            .iter()
            .filter(|install| install.channel == EngineChannel::Release)
            .filter(|install| !kept.contains(install) && !in_use.contains(&install.version))
            .filter(|install| remove_folder(self.root(), install).is_ok())
            .map(|install| install.version.clone())
            .collect()
    }
}

fn remove_folder(root: &Path, install: &EngineInstall) -> Result<(), UpdateError> {
    if install.channel == EngineChannel::Dev {
        // The build stays where it was built; only the registration goes.
        return std::fs::remove_file(install.folder.join("install.json"))
            .map_err(|e| UpdateError::io("install.json", &e));
    }
    let trash = root.join(format!(
        ".removed-{}",
        install
            .folder
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
    ));
    let _ = std::fs::remove_dir_all(&trash);
    std::fs::rename(&install.folder, &trash)
        .map_err(|e| UpdateError::io("the engine folder", &e))?;
    std::fs::remove_dir_all(&trash).map_err(|e| UpdateError::io("the engine folder", &e))
}

/// The version of a Windows build folder: the `<version>.manifest` file written next to the executable.
pub fn dev_version(build_dir: &Path) -> Option<EngineVersion> {
    std::fs::read_dir(build_dir)
        .ok()?
        .filter_map(Result::ok)
        .find_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            let version = name.strip_suffix(".manifest")?;
            let parts: Vec<&str> = version.split('.').collect();
            let numeric = parts.len() == 4
                && parts
                    .iter()
                    .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()));
            numeric.then(|| EngineVersion(version.to_string()))
        })
}
