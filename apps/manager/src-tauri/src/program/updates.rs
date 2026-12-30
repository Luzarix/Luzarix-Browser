//! Updates of the program from the project's releases (`plugins.updater` of the Tauri configuration): one installer
//! brings the manager, `lbd`, `lbctl` and `lb-mcp`, signed with the project's update key. Found when the manager starts
//! and every six hours, downloaded and checked while it runs, installed when it closes. A request carries nothing but
//! the program's version. A build without the update key (every build before the first release) looks for nothing.
//! A copy that was unpacked takes the archive of the version instead of its installer ([`super::unpacked`]).

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_updater::{Error, Update, UpdaterExt};

use super::leftovers::clear_installers;
use super::preferences::{self, UpdateMode};
use super::{copy, unpacked};

/// Tells the window the new [`Stage`].
const EVENT: &str = "program-update";
const FIRST_CHECK: Duration = Duration::from_secs(15);
const EVERY: Duration = Duration::from_secs(6 * 60 * 60);
/// The entry of `updates.json` with the archive for unpacked copies (`ci/program_build.py`).
const ARCHIVE: &str = "windows-x86_64-portable";
/// The window hears of the download at every such part of it.
const STEP: u64 = 512 * 1024;

/// Where an update stands.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(tag = "stage", rename_all = "snake_case")]
pub enum Stage {
    /// This build has no update key: it knows of no releases.
    Off,
    /// Not looked for yet.
    #[default]
    Unknown,
    /// Asking the project's releases.
    Checking,
    /// Nothing newer.
    Latest,
    /// A newer version waits to be downloaded.
    Available {
        version: String,
        notes: Option<String>,
    },
    /// On its way.
    Downloading {
        version: String,
        done: u64,
        total: Option<u64>,
    },
    /// Checked; installed when the manager closes.
    Ready { version: String },
    /// The last attempt failed.
    Failed { message: String },
}

/// The update of this run of the manager; clones share it.
#[derive(Clone, Default)]
pub struct ProgramUpdates {
    shared: Arc<Shared>,
}

#[derive(Default)]
struct Shared {
    stage: Mutex<Stage>,
    found: Mutex<Option<Update>>,
    /// The checked installer, or the archive of an unpacked copy.
    file: Mutex<Option<Vec<u8>>>,
    /// One check or download at a time.
    busy: tokio::sync::Mutex<()>,
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Whether this build can check a release: the update key is part of its configuration.
pub fn has_key(app: &AppHandle) -> bool {
    let updater = app.config().plugins.0.get("updater");
    updater.is_some_and(|updater| {
        updater["pubkey"]
            .as_str()
            .is_some_and(|key| !key.is_empty())
    })
}

impl ProgramUpdates {
    /// The stage now.
    pub fn stage(&self) -> Stage {
        lock(&self.shared.stage).clone()
    }

    fn enter(&self, app: &AppHandle, stage: Stage) {
        lock(&self.shared.stage).clone_from(&stage);
        let _ = app.emit(EVENT, stage);
    }

    /// Looks for a newer version; with `download`, fetches it at once.
    pub async fn check(&self, app: &AppHandle, download: bool) {
        if !has_key(app) {
            return self.enter(app, Stage::Off);
        }
        let _busy = self.shared.busy.lock().await;
        if matches!(self.stage(), Stage::Ready { .. }) {
            return;
        }
        self.enter(app, Stage::Checking);
        match newer(app).await {
            // No release yet: the answer has no manifest.
            Ok(None) | Err(Error::ReleaseNotFound) => self.enter(app, Stage::Latest),
            Err(error) => self.fail(app, &error),
            Ok(Some(update)) => {
                let version = update.version.clone();
                let notes = update.body.clone();
                *lock(&self.shared.found) = Some(update.clone());
                self.enter(app, Stage::Available { version, notes });
                if download {
                    self.fetch(app, &update).await;
                }
            }
        }
    }

    /// Downloads the version found.
    pub async fn download(&self, app: &AppHandle) {
        let _busy = self.shared.busy.lock().await;
        let found = lock(&self.shared.found).clone();
        if let Some(update) = found.filter(|_| !matches!(self.stage(), Stage::Ready { .. })) {
            self.fetch(app, &update).await;
        }
    }

    async fn fetch(&self, app: &AppHandle, update: &Update) {
        let version = &update.version;
        let progress = |done, total| Stage::Downloading {
            version: version.clone(),
            done,
            total,
        };
        self.enter(app, progress(0, None));
        let (mut done, mut told) = (0, 0);
        let chunk = |size: usize, total| {
            done += size as u64;
            if done - told >= STEP {
                told = done;
                self.enter(app, progress(done, total));
            }
        };
        match update.download(chunk, || ()).await {
            Err(error) => self.fail(app, &error),
            Ok(file) => {
                *lock(&self.shared.file) = Some(file);
                let version = version.clone();
                self.enter(app, Stage::Ready { version });
            }
        }
    }

    fn fail(&self, app: &AppHandle, error: &Error) {
        let message = error.to_string();
        self.enter(app, Stage::Failed { message });
    }

    /// Puts a version that is ready in place of this one; returns when there is none. An installer does it after this
    /// process, which then ends here. With `restart` the manager opens again afterwards.
    pub fn install(&self, app: &AppHandle, restart: bool) {
        let file = lock(&self.shared.file).take();
        let found = lock(&self.shared.found).take();
        let (Some(update), Some(file)) = (found, file) else {
            return;
        };
        // An error leaves this version as it is; the next start looks again.
        let Some(folder) = copy::unpacked() else {
            let _ = update.restart_after_install(restart).install(file);
            return;
        };
        match unpacked::replace(&file, &folder) {
            Ok(()) if restart => app.request_restart(),
            Ok(()) => {}
            Err(problem) => self.fail(app, &problem.into()),
        }
    }
}

/// The newest release when it is newer than this program.
async fn newer(app: &AppHandle) -> Result<Option<Update>, Error> {
    let mut builder = app.updater_builder();
    if copy::unpacked().is_some() {
        builder = builder.target(ARCHIVE);
    }
    builder.build()?.check().await
}

/// Looks for updates for the life of the program, as the person chose.
pub fn follow(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let updates = app.state::<ProgramUpdates>().inner().clone();
        tokio::time::sleep(FIRST_CHECK).await;
        clear_installers(&std::env::temp_dir(), &app.package_info().name);
        let folder = copy::unpacked().filter(|_| has_key(&app));
        if folder.is_some_and(|folder| unpacked::clear_replaced(&folder)) {
            lb_platform::shell::icons_changed();
        }
        loop {
            match preferences::read().updates {
                UpdateMode::Off => {}
                mode => updates.check(&app, mode == UpdateMode::Auto).await,
            }
            tokio::time::sleep(EVERY).await;
        }
    });
}

#[cfg(test)]
mod tests {
    use tauri_plugin_updater::RemoteRelease;

    /// The service reads the engines from the same document: the updater has to pass over them.
    #[test]
    fn the_updater_reads_updates_json_with_its_engines() {
        let text = include_str!("../../../../../docs/reference/examples/updates.json");
        let release: RemoteRelease = serde_json::from_str(text).expect("an update");
        assert_eq!(release.version.to_string(), "0.2.0");
        for (copy, file) in [
            ("windows-x86_64", "setup.exe"),
            (super::ARCHIVE, "portable.zip"),
        ] {
            let address = release.download_url(copy).expect("a file for the copy");
            let name = format!("/Luzarix-Browser-0.2.0-{file}");
            assert!(address.path().ends_with(&name));
        }
    }
}
