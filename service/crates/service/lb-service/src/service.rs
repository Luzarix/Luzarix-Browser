//! Shared state of the service.

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex, PoisonError};

use lb_api::methods::profiles::info::RunStatus;
use lb_profile_schema::ProfileId;

use lb_api::methods::service::settings::ServiceSettings;
use lb_server::{EventHub, MethodTable};
use lb_store::StoreLayout;
use lb_store::atomic_write::{is_json, read_with_fallback, write_atomic};
use lb_store::folders::FolderStore;
use lb_store::profiles::ProfileStore;
use lb_store::proxies::ProxyStore;
use lb_store::secrets::SecretStore;
use tokio::sync::watch;

use crate::errors::{ApiResult, from_store};
use crate::registry::Registry;
use crate::runtime::Runtime;
use crate::runtime::pid_files::cleanup_orphans;
use crate::updates::Updates;

/// Version of the service.
pub const SERVICE_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Everything handlers share.
#[derive(Debug)]
pub struct Service {
    /// Folders of the data folder.
    pub layout: StoreLayout,
    /// Profiles.
    pub profiles: ProfileStore,
    /// The folders they are in.
    pub folders: FolderStore,
    /// Proxies.
    pub proxies: ProxyStore,
    /// Secrets.
    pub secrets: SecretStore,
    /// Creators, run status and clients.
    pub registry: Registry,
    /// Running profiles.
    pub runtime: Runtime,
    /// The gateway of profile traffic.
    pub gateway: lb_gateway::Gateway,
    /// The client of the Tor network, for profiles that go through it.
    pub tor: Arc<lb_tor::Tor>,
    /// The DNS-over-HTTPS resolver of target names, for the server it was made for.
    pub(crate) target_names: Mutex<Option<crate::runtime::TargetNames>>,
    /// The GeoIP database, while it is needed.
    pub(crate) geoip: crate::runtime::geo_database::GeoDatabase,
    /// Its editions on disk.
    pub(crate) geoip_editions: crate::geoip::Editions,
    /// The device catalogue, with this computer's own card.
    pub catalog: crate::device_catalog::DeviceCatalog,
    /// The loop that reads this computer's card.
    pub own_gpu: crate::own_gpu::OwnGpu,
    /// Engine versions and updates.
    pub updates: Updates,
    /// Google's Widevine module for the engines.
    pub widevine: crate::widevine::Widevine,
    /// The extension every Google Chrome has.
    pub default_extension: crate::default_extension::DefaultExtension,
    /// Chrome's on-device translation for the engines.
    pub translation_models: crate::translation_models::TranslationModels,
    /// The lists Google keeps up to date for every Chrome.
    pub chrome_lists: crate::chrome_lists::ChromeLists,
    /// Video streams of pages.
    pub(crate) streams: crate::runtime::streams::Streams,
    /// DevTools endpoints of the running profiles.
    pub(crate) cdp: crate::runtime::cdp::CdpEndpoints,
    /// Pointers of the running profiles (natural input).
    pub(crate) pointers: crate::runtime::pointers::Pointers,
    /// Access to the API over the network.
    pub remote_access: crate::remote_access::RemoteAccess,
    /// Page models the clients were given last (`tracer.diff`).
    pub(crate) page_models: crate::runtime::page_models::PageModels,
    /// What the connections keep going in the engines.
    pub(crate) holdings: crate::runtime::holdings::Holdings,
    /// Held while the waiting extension changes of a closed profile are read and written.
    pub(crate) extension_work: tokio::sync::Mutex<()>,
    /// Events to clients.
    pub events: Arc<EventHub>,
    settings: Mutex<ServiceSettings>,
    shutdown: watch::Sender<bool>,
}

impl Service {
    /// Opens the service on a data folder; problems of unreadable profiles are returned for the log.
    pub fn open(
        layout: StoreLayout,
        events: Arc<EventHub>,
    ) -> ApiResult<(Arc<Service>, Vec<String>)> {
        let tor = Arc::new(lb_tor::arti::ArtiNetwork::at(layout.tor()));
        Service::open_with(layout, events, tor)
    }

    /// The same with another client of the Tor network, for tests.
    pub fn open_with(
        layout: StoreLayout,
        events: Arc<EventHub>,
        tor: Arc<dyn lb_tor::network::Network>,
    ) -> ApiResult<(Arc<Service>, Vec<String>)> {
        let (profiles, mut problems) = ProfileStore::open(layout.clone()).map_err(from_store)?;
        let (folders, unread) = FolderStore::open(&layout);
        problems.extend(unread);
        let orphans = cleanup_orphans(&layout);
        if orphans > 0 {
            problems.push(format!(
                "ended {orphans} engine hosts left by an earlier run"
            ));
        }
        let (catalog, left_out) = crate::device_catalog::DeviceCatalog::open(layout.catalog())?;
        problems.extend(left_out);
        let registry = Registry::open(layout.root().join("owners.json")).map_err(from_store)?;
        let (shutdown, _) = watch::channel(false);
        let service = Service {
            widevine: crate::widevine::Widevine::new(layout.widevine()),
            default_extension: crate::default_extension::DefaultExtension::new(
                layout.default_extension(),
            ),
            translation_models: crate::translation_models::TranslationModels::new(
                layout.translate_kit(),
            ),
            chrome_lists: crate::chrome_lists::ChromeLists::new(&layout.components()),
            settings: Mutex::new(read_settings(&layout)),
            runtime: Runtime::new(lb_engine_store::EngineStore::new(layout.engines())),
            folders,
            proxies: ProxyStore::new(layout.clone()),
            secrets: SecretStore::new(layout.clone()),
            layout,
            profiles,
            registry,
            gateway: lb_gateway::Gateway::new(lb_gateway::Limits::default()),
            tor: lb_tor::Tor::of(tor, lb_tor::Limits::default()),
            target_names: Mutex::new(None),
            geoip: crate::runtime::geo_database::GeoDatabase::default(),
            geoip_editions: crate::geoip::Editions::default(),
            catalog,
            own_gpu: crate::own_gpu::OwnGpu::default(),
            updates: Updates::from_build(),
            streams: crate::runtime::streams::Streams::default(),
            cdp: crate::runtime::cdp::CdpEndpoints::default(),
            pointers: crate::runtime::pointers::Pointers::default(),
            remote_access: crate::remote_access::RemoteAccess::default(),
            page_models: crate::runtime::page_models::PageModels::default(),
            holdings: crate::runtime::holdings::Holdings::default(),
            extension_work: tokio::sync::Mutex::new(()),
            events,
            shutdown,
        };
        problems.extend(service.settle());
        Ok((Arc::new(service), problems))
    }

    /// Clears what an earlier run left behind, gives the secrets the protection their folder needs, and keeps the folders
    /// the profiles name; problems for the log.
    fn settle(&self) -> Vec<String> {
        crate::transfer::clean_scratch(self);
        crate::own_gpu::clean_scratch(self);
        let secrets = self.secrets.settle().err();
        let unread = secrets.map(|problem| format!("the secrets cannot be read here: {problem}"));
        let unnamed = crate::folders::keep_named(self);
        unread.into_iter().chain(unnamed).collect()
    }

    /// The method table with every implemented handler.
    pub fn methods(self: &Arc<Self>) -> MethodTable {
        let mut table = MethodTable::new();
        crate::handlers::register_all(&mut table, self);
        table
    }

    /// Current settings.
    pub fn settings(&self) -> ServiceSettings {
        self.settings
            .lock()
            .map(|s| s.clone())
            .unwrap_or_else(|_| default_settings())
    }

    /// Replaces the settings and stores them.
    pub fn set_settings(&self, settings: ServiceSettings) -> ApiResult<ServiceSettings> {
        self.change_settings(settings.clone(), |_| Ok(()))?;
        Ok(settings)
    }

    /// Replaces the settings when `allows` agrees with the ones they replace, and answers those. Nobody changes them
    /// between the two.
    pub(crate) fn change_settings(
        &self,
        settings: ServiceSettings,
        allows: impl FnOnce(&ServiceSettings) -> ApiResult<()>,
    ) -> ApiResult<ServiceSettings> {
        let mut current = self.settings.lock().unwrap_or_else(PoisonError::into_inner);
        allows(&current)?;
        let bytes = serde_json::to_vec_pretty(&settings).unwrap_or_default();
        write_atomic(&self.layout.service_settings(), &bytes).map_err(|e| from_store(e.into()))?;
        Ok(std::mem::replace(&mut *current, settings))
    }

    /// Number of profiles that are starting, running or stopping.
    pub fn running_count(&self) -> u64 {
        self.registry.active().len() as u64
    }

    /// Profiles with a run status.
    pub fn profiles_with_status(&self, status: RunStatus) -> BTreeSet<ProfileId> {
        if status != RunStatus::Stopped {
            return self.registry.with_status(status).into_iter().collect();
        }
        let elsewhere: BTreeSet<ProfileId> = [
            RunStatus::Starting,
            RunStatus::Running,
            RunStatus::Stopping,
            RunStatus::Crashed,
        ]
        .into_iter()
        .flat_map(|other| self.registry.with_status(other))
        .collect();
        self.profiles
            .ids()
            .into_iter()
            .filter(|id| !elsewhere.contains(id))
            .collect()
    }

    /// Stops every profile cleanly and lets the service end (the main loop watches [`Service::shutdown_requested`]).
    pub async fn end(self: &Arc<Self>) {
        crate::runtime::stop::stop_all(self).await;
        let _ = self.shutdown.send(true);
    }

    /// A receiver that turns `true` when a shutdown is requested.
    pub fn shutdown_requested(&self) -> watch::Receiver<bool> {
        self.shutdown.subscribe()
    }
}

fn default_settings() -> ServiceSettings {
    ServiceSettings::default()
}

fn read_settings(layout: &StoreLayout) -> ServiceSettings {
    read_with_fallback(&layout.service_settings(), is_json)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_else(default_settings)
}
