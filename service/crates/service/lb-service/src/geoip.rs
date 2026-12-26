//! The built-in GeoIP database on disk. The first profile needs it for its time zone and languages, and it is 60 MB: the
//! service fetches it as soon as it starts without one, not when a profile waits for it, and takes the edition of a new
//! month while the one before serves.

use std::path::PathBuf;
use std::sync::Arc;

use lb_geo::update::{DBIP_SOURCE, ensure, kept};

use crate::components::Rounds;
use crate::runtime::geo::OFFLINE;
use crate::service::Service;

/// The rounds of the loop, and the turn to download.
#[derive(Debug, Default)]
pub struct Editions {
    rounds: Rounds,
    turn: tokio::sync::Mutex<()>,
}

fn folder(service: &Service) -> PathBuf {
    service.layout.catalog().join("geoip")
}

/// The file of the edition that serves now; a service without one downloads it. Everybody who needs it at the same time
/// waits for one download.
pub(crate) async fn edition(service: &Service) -> Result<PathBuf, String> {
    match kept(&folder(service)) {
        Some(edition) => Ok(edition),
        None => newest(service).await,
    }
}

/// The file of this month's edition, downloaded when it is missing.
async fn newest(service: &Service) -> Result<PathBuf, String> {
    let _turn = service.geoip_editions.turn.lock().await;
    let today = time::OffsetDateTime::now_utc().date();
    let edition = ensure(&folder(service), DBIP_SOURCE, today).await;
    edition.map_err(|e| e.to_string())
}

/// The loop of `lbd`.
pub async fn run(service: Arc<Service>) {
    let service = service.as_ref();
    let rounds = &service.geoip_editions.rounds;
    if kept(&folder(service)).is_none() {
        rounds.wake();
    }
    rounds.run(|| round(service)).await;
}

/// One round; the user's own database (a setting) needs none of ours. Returns whether nothing went wrong.
async fn round(service: &Service) -> bool {
    if service.settings().geoip_database.is_some() || std::env::var_os(OFFLINE).is_some() {
        return true;
    }
    let before = kept(&folder(service));
    match newest(service).await {
        Ok(edition) if Some(&edition) != before.as_ref() => {
            let edition = edition.file_name().unwrap_or_default().to_string_lossy();
            tracing::info!(%edition, "GeoIP database fetched");
        }
        Ok(_) => {}
        Err(problem) => {
            tracing::warn!(%problem, "GeoIP database");
            return false;
        }
    }
    true
}
