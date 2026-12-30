//! Chrome's on-device translation for the engines (`Translator`, surface row 37). Chrome downloads Google's
//! TranslateKit library and the pair's language pack when a page first asks for a translator; the engine has no
//! component updater, so the service keeps them ready while the `translation_models` setting is on (the default): the
//! library, English with Spanish and French, and the pack of every language a profile speaks. The first check comes
//! a minute after the start, then once a day; a pack that is missing is fetched at once when its profile starts.
//! Hosts get every installed pack before they start, and running hosts get packs that arrive later. While the setting
//! is off hosts get none and the downloaded files are removed. A failed download only leaves profiles without
//! translators.
//!
//! Google is asked directly. A profile that goes through Tor is therefore no reason to ask: the pack would tell where its
//! exit is. It gets the packs that are there.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use lb_api::methods::service::info::TranslationModels as Status;
use lb_engine_store::component::{ComponentStore, Requester, UPDATE_URL};
use lb_engine_store::translate_kit::{self, Models, Pack, TranslateKitStore};
use lb_profile_schema::ProfileId;
use lb_profile_schema::locale::LanguageTag;
use tokio::sync::Notify;

use crate::components::{CHECK_INTERVAL, TICK, requester};
use crate::service::Service;

/// The folder of the library and the packs, and the wake-up of their loop.
#[derive(Debug)]
pub struct TranslationModels {
    store: TranslateKitStore,
    wake: Notify,
}

impl TranslationModels {
    /// The files kept in `folder` (`StoreLayout::translate_kit`).
    pub fn new(folder: PathBuf) -> TranslationModels {
        TranslationModels {
            store: TranslateKitStore::new(folder),
            wake: Notify::new(),
        }
    }

    /// Runs the loop's next round now (the setting changed, a pack is missing).
    pub fn wake(&self) {
        self.wake.notify_one();
    }
}

fn given(service: &Service) -> Option<Models> {
    service
        .settings()
        .translation_models
        .then(|| service.translation_models.store.installed())
        .flatten()
}

/// What the engines get now.
pub fn status(service: &Service) -> Option<Status> {
    given(service).map(|models| Status {
        library: models.library.version,
        language_packs: models
            .packs
            .iter()
            .map(|(pack, _)| pack.folder.to_string())
            .collect(),
    })
}

/// Before a host starts: the library and the packs in its folder, or none while the setting is off. A pack that the
/// languages of `profile` ask for and the service lacks is fetched now.
pub(crate) fn prepare_host(service: &Service, profile: &ProfileId, host_data: &Path) {
    let models = given(service);
    if let Err(error) = translate_kit::place(models.as_ref(), host_data) {
        tracing::warn!(%error, "the translation models could not be given to an engine host");
    }
    let wanted = packs(&asked_by(service, profile));
    let has = |pack: &Pack| {
        models
            .iter()
            .any(|m| m.packs.iter().any(|(p, _)| *p == pack))
    };
    if service.settings().translation_models && !wanted.into_iter().all(has) {
        service.translation_models.wake();
    }
}

fn packs(languages: &[LanguageTag]) -> Vec<&'static Pack> {
    translate_kit::wanted(languages.iter().map(|tag| tag.0.as_str()))
}

/// The languages a profile asks for: its own list, else the one pinned from its exit; none when it goes through Tor.
fn asked_by(service: &Service, profile: &ProfileId) -> Vec<LanguageTag> {
    let Ok((profile, state)) = service.profiles.get(profile) else {
        return Vec::new();
    };
    if profile.network.route.tor().is_some() {
        return Vec::new();
    }
    let own = profile.locale.languages.value().cloned();
    let list = own.or(state.resolved.languages);
    list.map(|list| list.0).unwrap_or_default()
}

/// The packs that Google is asked for.
pub fn wanted(service: &Service) -> Vec<&'static Pack> {
    let ids = service.profiles.ids();
    let languages: Vec<LanguageTag> = ids.iter().flat_map(|id| asked_by(service, id)).collect();
    packs(&languages)
}

/// The loop of `lbd`.
pub async fn run(service: Arc<Service>) {
    tokio::time::sleep(crate::updates::FIRST_CHECK).await;
    loop {
        round(&service).await;
        let _ = tokio::time::timeout(TICK, service.translation_models.wake.notified()).await;
    }
}

/// One round: removes the files while the setting is off, else fetches what is missing or due for a check and drops
/// the packs no profile needs.
pub async fn round(service: &Service) {
    let store = &service.translation_models.store;
    if !service.settings().translation_models {
        store.remove();
        return;
    }
    let Some(requester) = requester(service) else {
        return;
    };
    let packs = wanted(service);
    store.keep_packs(&packs);
    let mut news = refresh(&store.library(), "library", &requester).await;
    for pack in packs {
        news |= refresh(&store.pack(pack), pack.folder, &requester).await;
    }
    if news {
        add_to_running(service);
    }
}

/// Fetches one component when its check is due; returns whether a version came.
async fn refresh(component: &ComponentStore, name: &str, requester: &Requester) -> bool {
    if !component.due(CHECK_INTERVAL) {
        return false;
    }
    match component.refresh(UPDATE_URL, requester).await {
        Ok(Some(version)) => {
            tracing::info!(name, %version, "translation model installed");
            true
        }
        Ok(None) => false,
        Err(problem) => {
            tracing::warn!(%problem, "translation model update check");
            false
        }
    }
}

/// Chrome registers a pack when a page first asks for its pair, so a running host can still get one it lacks.
fn add_to_running(service: &Service) {
    let Some(models) = given(service) else {
        return;
    };
    for id in service.registry.active() {
        let host_data = service.layout.host_data(&id);
        if !host_data.is_dir() {
            continue;
        }
        if let Err(error) = translate_kit::add(&models, &host_data) {
            tracing::warn!(profile = %id.0, %error, "a running host did not get the new translation models");
        }
    }
}
