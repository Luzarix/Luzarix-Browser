//! The GeoIP database in memory: read when a place is asked for and dropped a minute after the last use, since the
//! city database takes 130 MB and a profile needs it only before its first run. Not mapped: on Windows a mapped file
//! cannot be replaced, and it may be the user's own.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use lb_geo::GeoIpDb;
use tokio::time::Instant;

const KEPT: Duration = Duration::from_secs(60);

#[derive(Debug)]
struct Held {
    path: PathBuf,
    database: Arc<GeoIpDb>,
    used: Instant,
}

/// The database used last, while it is needed.
#[derive(Debug, Clone, Default)]
pub(crate) struct GeoDatabase {
    held: Arc<Mutex<Option<Held>>>,
    fetching: Arc<tokio::sync::Mutex<()>>,
}

impl GeoDatabase {
    fn held(&self) -> MutexGuard<'_, Option<Held>> {
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The turn to download the database: everybody who needs it at the same time waits for one download.
    pub(crate) async fn fetching(&self) -> tokio::sync::MutexGuard<'_, ()> {
        self.fetching.lock().await
    }

    /// The database in the file `path`, read outside the threads that serve everything else.
    pub(crate) async fn read(&self, path: PathBuf) -> Result<Arc<GeoIpDb>, String> {
        let databases = self.clone();
        tokio::task::spawn_blocking(move || databases.open(&path))
            .await
            .map_err(|e| e.to_string())?
    }

    /// The database in the file `path`.
    fn open(&self, path: &Path) -> Result<Arc<GeoIpDb>, String> {
        let mut held = self.held();
        if let Some(held) = held.as_mut().filter(|held| held.path == path) {
            held.used = Instant::now();
            return Ok(held.database.clone());
        }
        let database = Arc::new(GeoIpDb::open(path).map_err(|e| e.to_string())?);
        let first = held.is_none();
        *held = Some(Held {
            path: path.to_path_buf(),
            database: database.clone(),
            used: Instant::now(),
        });
        if first {
            tokio::spawn(self.clone().drop_when_idle());
        }
        Ok(database)
    }

    async fn drop_when_idle(self) {
        loop {
            let Some(until) = self.held().as_ref().map(|held| held.used + KEPT) else {
                return;
            };
            tokio::time::sleep_until(until).await;
            let mut held = self.held();
            if held
                .as_ref()
                .is_some_and(|held| held.used + KEPT <= Instant::now())
            {
                *held = None;
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../io/lb-geo/tests/fixtures/city-test.mmdb"
    );

    #[tokio::test(start_paused = true)]
    async fn the_database_stays_while_it_is_used_and_goes_a_minute_after() {
        let held = GeoDatabase::default();
        let first = held.open(Path::new(FILE)).expect("fixture");
        tokio::time::sleep(Duration::from_secs(40)).await;
        let again = held.open(Path::new(FILE)).expect("held");
        assert!(Arc::ptr_eq(&first, &again), "one copy for every use");
        tokio::time::sleep(Duration::from_secs(40)).await;
        assert!(held.held().is_some(), "used 40 seconds ago");
        tokio::time::sleep(Duration::from_secs(30)).await;
        assert!(held.held().is_none(), "nobody asked for a minute");
        drop((first, again));
        held.open(Path::new(FILE)).expect("read again");
        tokio::time::sleep(Duration::from_secs(70)).await;
        assert!(held.held().is_none(), "dropped every time");
    }
}
