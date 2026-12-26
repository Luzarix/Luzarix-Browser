//! The graphics card of this computer (ADR 0017). A page sees what the real card draws and computes, so a profile claims
//! that card or one of its architecture; the built-in catalogue knows only a few. The service therefore reads the card
//! once, the way a page would: the engine starts for some seconds without a window, without a way to the network and
//! with no card claimed, and a page of its own asks WebGL and WebGPU ([`read`]). The set goes into the catalogue of this
//! service ([`crate::device_catalog`]). It is read again when the adapters or Chrome's major version changed.

mod read;

use std::sync::Arc;
use std::time::Duration;

use lb_api::methods::engines::choice::EngineChoice;
use lb_catalog::Catalog;
use lb_catalog::collected::{gpu_name, gpu_vendor};
use lb_catalog::reading::{Computer, major, record};
use lb_catalog::records::Origin;
use lb_engine_store::EngineInstall;
use lb_platform::host::HostFacts;

use crate::components::Rounds;
use crate::device_catalog::Conditions;
use crate::fingerprint::host_os;
use crate::service::Service;

pub use read::clean_scratch;

/// How long the first profile waits until the card is read (some seconds, more on a busy computer).
const FIRST_READING: Duration = Duration::from_secs(60);

/// The rounds of the loop.
#[derive(Debug, Default)]
pub struct OwnGpu {
    rounds: Rounds,
}

impl OwnGpu {
    /// Runs the loop's next round now (an engine was installed).
    pub(crate) fn wake(&self) {
        self.rounds.wake();
    }
}

/// The cards the OS names (what it draws with when there is none is not one).
fn cards(facts: &HostFacts) -> Vec<(String, Option<u32>)> {
    let named = facts.gpus.iter().map(|g| (g.name.clone(), g.memory_mb));
    named
        .filter(|(name, _)| gpu_vendor(name) != "microsoft")
        .collect()
}

/// Whether the only card of the computer is one that was recorded in genuine Chrome of this major version: then there is
/// nothing to read.
fn recorded(catalog: &Catalog, cards: &[(String, Option<u32>)], chrome: &str) -> bool {
    let [(name, _)] = cards else {
        return false;
    };
    let is_it = |set: &lb_catalog::records::gpu::GpuSetRecord| {
        set.source.origin == Origin::OwnerDevice
            && set.read_with.iter().any(|version| version == chrome)
            && gpu_name(&set.unmasked_renderer) == *name
    };
    catalog.gpu_sets.iter().any(is_it)
}

/// The engine to read with and the conditions of the reading, when one is due.
fn due(service: &Service, facts: &HostFacts) -> Option<(EngineInstall, Conditions)> {
    let engines = &service.runtime.engines;
    let install = engines.resolve(&EngineChoice::default()).ok()?;
    let adapters = cards(facts);
    let chrome = major(&install.version.0)?.to_string();
    if adapters.is_empty() || recorded(&service.catalog.current(), &adapters, &chrome) {
        return None;
    }
    let now = Conditions { adapters, chrome };
    (service.catalog.read_on().as_ref() != Some(&now)).then_some((install, now))
}

/// Before a model is made: the first time, the card is read now and this waits for it.
pub(crate) async fn known(service: &Service) {
    let unread = service.catalog.read_on().is_none();
    if unread && due(service, &lb_platform::host::recent_facts()).is_some() {
        let rounds = &service.own_gpu.rounds;
        rounds
            .fetch_now("the computer's graphics card", FIRST_READING)
            .await;
    }
}

/// The loop of `lbd`.
pub async fn run(service: Arc<Service>) {
    let service = service.as_ref();
    if service.catalog.read_on().is_none() {
        service.own_gpu.wake();
    }
    service.own_gpu.rounds.run(|| round(service)).await;
}

/// One round: reads the card when that is due. Returns whether nothing went wrong.
async fn round(service: &Service) -> bool {
    match read_card(service, &lb_platform::host::facts()).await {
        Ok(None) => true,
        Ok(Some(set)) => {
            tracing::info!(%set, "the computer's graphics card was read");
            true
        }
        Err(problem) => {
            tracing::warn!(%problem, "the computer's graphics card could not be read");
            false
        }
    }
}

/// Reads the card of the computer with these `facts` when that is due, and keeps its set; returns the set's id.
pub async fn read_card(service: &Service, facts: &HostFacts) -> Result<Option<String>, String> {
    let Some((install, conditions)) = due(service, facts) else {
        return Ok(None);
    };
    let reading = read::reading(service, &install).await?;
    let class = if facts.portable { "laptop" } else { "desktop" };
    let computer = Computer {
        os: host_os(),
        class: class.into(),
        adapters: conditions.adapters.clone(),
        browser: install.version.0.clone(),
        read_on: time::OffsetDateTime::now_utc().date().to_string(),
    };
    let set = record(reading, &computer).map_err(|e| e.to_string())?;
    let kept = service.catalog.set_own(&set, conditions);
    kept.map(|reference| Some(reference.set.0))
        .map_err(|e| e.message)
}

#[cfg(test)]
mod tests;
