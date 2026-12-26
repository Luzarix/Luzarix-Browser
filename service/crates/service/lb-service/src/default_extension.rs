//! The extension every Google Chrome has (ADR 0016): Google puts "Google Docs Offline" into each profile of its own
//! builds, and any page may load a file of it, so a browser without it is not Google Chrome to a page that asks. The
//! service keeps the package of the Chrome Web Store once for all profiles, fetched like Google's other components
//! and its signatures checked, and lays it into a profile before its first start. From then on it is the profile's:
//! Chrome's own updater keeps it up to date, and the user may switch it off or remove it like any other.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use lb_engine_store::component::{self, Component, Requester, UPDATE_URL, stamp};
use lb_extensions::identity::id_of;
use lb_extensions::pending::{Pending, lay};
use lb_extensions::{ExtensionError, Library, Package, installed};
use lb_profile_schema::start::ExtensionId;
use lb_profile_schema::{Profile, ProfileId};

use crate::components::{CHECK_INTERVAL, Rounds, requester};
use crate::extensions::closed;
use crate::service::Service;

/// Its id.
pub const ID: &str = "ghbmnnjooekpmoecnnnilnnbdlolhkhi";

/// Its name in the log.
const NAME: &str = "Google Docs Offline";

/// Most bytes of its package (0.2 MB in 2026).
const MAX_PACKAGE: usize = 8 << 20;

/// How long the first profile waits for its download.
const FIRST_PACKAGE: Duration = Duration::from_secs(10);

/// The service's copy of the package and the rounds of its loop.
#[derive(Debug)]
pub struct DefaultExtension {
    root: PathBuf,
    rounds: Rounds,
}

impl DefaultExtension {
    /// The package kept in `folder` (`StoreLayout::default_extension`).
    pub fn new(folder: PathBuf) -> DefaultExtension {
        DefaultExtension {
            root: folder,
            rounds: Rounds::default(),
        }
    }

    /// Runs the loop's next round now (an engine was installed).
    pub(crate) fn wake(&self) {
        self.rounds.wake();
    }

    fn library(&self) -> Library {
        Library::in_folder(self.root.clone())
    }

    fn package(&self) -> Option<Package> {
        self.library().list().into_iter().find(is_it)
    }
}

/// Whether `id` is the extension's.
pub(crate) fn is_default(id: &ExtensionId) -> bool {
    id.0 == ID
}

fn is_it(package: &Package) -> bool {
    package
        .key
        .as_deref()
        .is_some_and(|k| is_default(&id_of(k)))
}

/// The package; a service that has none yet fetches it now and waits a little.
pub(crate) async fn package(service: &Service) -> Option<Package> {
    let own = &service.default_extension;
    if own.package().is_none() {
        own.rounds.fetch_now(NAME, FIRST_PACKAGE).await;
    }
    own.package()
}

/// Before the start of a profile that never ran: the extension waits in its folder, switched on. A profile that ran
/// has it already, or its user removed it.
pub(crate) async fn prepare_profile(service: &Service, id: &ProfileId) {
    let user_data = service.layout.user_data(id);
    if installed::ran(&user_data) || has(&user_data) {
        return;
    }
    let Some(package) = package(service).await else {
        return;
    };
    let wishes = (true, None);
    if let Err(problem) = closed::install(service, id, user_data, package, wishes).await {
        tracing::warn!(profile = %id.0, problem = %problem.message, "{NAME} could not be given to the profile");
    }
}

fn has(user_data: &Path) -> bool {
    installed::read(user_data)
        .iter()
        .any(|one| is_default(&one.id))
}

/// Keeps the extension in a profile from a transfer file. The sender's copy counts only when the import `confirmed` its
/// extensions; otherwise, or when the file came without it, the service's own `package` takes its place.
pub(crate) fn keep_in_import(
    profile: &mut Profile,
    user_data: &Path,
    confirmed: bool,
    package: Option<&Package>,
) {
    let on = &mut profile.start.extensions;
    let had = on.iter().any(is_default);
    if !confirmed {
        on.clear();
    }
    if !had || confirmed && has(user_data) {
        return;
    }
    on.retain(|id| !is_default(id));
    let own = package.map(|package| replace(user_data, &profile.id, package));
    match own {
        Some(Ok(())) => profile.start.extensions.push(ExtensionId(ID.into())),
        Some(Err(problem)) => {
            tracing::warn!(problem = %problem.message, "{NAME} stays off in an imported profile");
        }
        None => tracing::warn!("{NAME} stays off in an imported profile: no package yet"),
    }
}

/// At the next start the extension in `user_data` goes with its data and `package` comes in its place.
fn replace(user_data: &Path, id: &ProfileId, package: &Package) -> Result<(), ExtensionError> {
    let mut pending = Pending::of(user_data);
    pending.remove(&ExtensionId(ID.into()), true)?;
    let laid = lay(user_data, id, package)?;
    pending.install(&laid, package);
    pending.save()
}

/// The loop of `lbd`.
pub async fn run(service: Arc<Service>) {
    let service = service.as_ref();
    let own = &service.default_extension;
    if own.package().is_none() {
        own.wake();
    }
    own.rounds.run(|| round(service)).await;
}

/// One round: asks Google when a check is due. Returns whether nothing went wrong.
async fn round(service: &Service) -> bool {
    let own = &service.default_extension;
    let have = own.package().map(|package| package.version);
    if have.is_some() && !stamp::older_than(&own.root, CHECK_INTERVAL) {
        return true;
    }
    let Some(requester) = requester(service) else {
        return true;
    };
    match fetch(own, &requester, have.as_deref()).await {
        Ok(Some(version)) => tracing::info!(%version, "{NAME} fetched for the profiles"),
        Ok(None) => {}
        Err(problem) => {
            tracing::warn!(%problem, "{NAME}: update check");
            return false;
        }
    }
    stamp::mark(&own.root);
    true
}

/// Takes in a version after `have` when the store has one.
async fn fetch(
    own: &DefaultExtension,
    requester: &Requester,
    have: Option<&str>,
) -> Result<Option<String>, String> {
    let wanted = Component {
        app_id: ID,
        name: NAME.into(),
        max_package: MAX_PACKAGE,
    };
    let fetched = component::newer(&wanted, UPDATE_URL, requester, have)
        .await
        .map_err(|e| e.to_string())?;
    let Some(fetched) = fetched else {
        return Ok(None);
    };
    let (library, root) = (own.library(), own.root.clone());
    tokio::task::spawn_blocking(move || take_in(&library, &root, &fetched.package))
        .await
        .map_err(|e| e.to_string())?
        .map(Some)
}

/// Checks the signatures of `crx`, keeps it in place of the older one and tells its version.
fn take_in(library: &Library, root: &Path, crx: &[u8]) -> Result<String, String> {
    let file = root.join("package.crx");
    std::fs::create_dir_all(root)
        .and_then(|()| std::fs::write(&file, crx))
        .map_err(|e| e.to_string())?;
    let added = library.add(&file);
    let _ = std::fs::remove_file(&file);
    let package = added.map_err(|e| e.message)?;
    if !package.from_store || !is_it(&package) {
        let _ = library.remove(&package.id);
        return Err("the package is not signed by the store as this extension".into());
    }
    for older in library.list().iter().filter(|p| p.id != package.id) {
        let _ = library.remove(&older.id);
    }
    Ok(package.version)
}

#[cfg(test)]
mod tests;
