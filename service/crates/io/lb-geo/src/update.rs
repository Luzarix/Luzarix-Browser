//! The built-in GeoIP database: DB-IP Lite City (CC BY 4.0 — attribution in `NOTICE` and the About screen),
//! downloaded by [`ensure`] and replaced by the next month's edition; the newest copy on disk ([`kept`]) serves meanwhile
//! and while a download fails. The user's own database (a setting) is used as it is.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::Duration;

use flate2::read::GzDecoder;
use time::{Date, Month};

use crate::error::{GeoError, GeoResult};
use crate::geoip_db::GeoIpDb;

/// Where DB-IP publishes the monthly edition (`{month}` = `YYYY-MM`).
pub const DBIP_SOURCE: &str = "https://download.db-ip.com/free/dbip-city-lite-{month}.mmdb.gz";

/// The largest download and the largest database accepted.
const LARGEST_DOWNLOAD: usize = 256 << 20;
const LARGEST_DATABASE: u64 = 512 << 20;

const PREFIX: &str = "dbip-city-lite-";

/// `YYYY-MM` of a date.
pub fn month_of(date: Date) -> String {
    format!("{:04}-{:02}", date.year(), u8::from(date.month()))
}

/// The month before `date`'s.
fn month_before(date: Date) -> String {
    let (year, month) = match date.month() {
        Month::January => (date.year() - 1, 12),
        other => (date.year(), u8::from(other) - 1),
    };
    format!("{year:04}-{month:02}")
}

/// The file of a month's edition.
pub fn file_name(month: &str) -> String {
    format!("{PREFIX}{month}.mmdb")
}

/// The newest edition in `folder`.
pub fn kept(folder: &Path) -> Option<PathBuf> {
    let mut found: Vec<PathBuf> = std::fs::read_dir(folder)
        .ok()?
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|path| {
            path.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with(PREFIX) && n.ends_with(".mmdb"))
        })
        .collect();
    found.sort();
    found.pop()
}

/// The database file for `today`: this month's edition, downloading it from `source` when missing (or last month's
/// when this month's is not out yet); the newest copy on disk when downloads fail.
pub async fn ensure(folder: &Path, source: &str, today: Date) -> GeoResult<PathBuf> {
    let current = folder.join(file_name(&month_of(today)));
    if current.exists() {
        return Ok(current);
    }
    std::fs::create_dir_all(folder).map_err(|e| GeoError::Download(e.to_string()))?;
    let mut problem = GeoError::Download("no edition".into());
    for month in [month_of(today), month_before(today)] {
        let target = folder.join(file_name(&month));
        if target.exists() {
            return Ok(target);
        }
        match download(&source.replace("{month}", &month), &target).await {
            Ok(()) => {
                prune(folder, &target);
                return Ok(target);
            }
            Err(e) => problem = e,
        }
    }
    kept(folder).ok_or(problem)
}

async fn download(url: &str, target: &Path) -> GeoResult<()> {
    let failed = |why: String| GeoError::Download(format!("{url}: {why}"));
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(600))
        .build()
        .map_err(|e| failed(e.to_string()))?;
    let response = client
        .get(url)
        .send()
        .await
        .map_err(|e| failed(e.to_string()))?;
    if !response.status().is_success() {
        return Err(failed(format!("HTTP {}", response.status())));
    }
    let packed = response.bytes().await.map_err(|e| failed(e.to_string()))?;
    if packed.len() > LARGEST_DOWNLOAD {
        return Err(failed("too large".into()));
    }
    let to = target.to_path_buf();
    // Unpacking 130 MB takes a second or more: not on the threads that serve everything else.
    tokio::task::spawn_blocking(move || unpack(&packed, &to))
        .await
        .map_err(|e| failed(e.to_string()))?
        .map_err(|e| failed(e.to_string()))
}

/// Writes the database packed in `packed` to `target`, once it has proved to be one.
fn unpack(packed: &[u8], target: &Path) -> GeoResult<()> {
    let failed = |e: std::io::Error| GeoError::Download(e.to_string());
    let mut database = Vec::new();
    GzDecoder::new(packed)
        .take(LARGEST_DATABASE)
        .read_to_end(&mut database)
        .map_err(failed)?;
    let partial = target.with_extension("partial");
    std::fs::write(&partial, &database).map_err(failed)?;
    if let Err(problem) = GeoIpDb::from_bytes(database) {
        let _ = std::fs::remove_file(&partial);
        return Err(problem);
    }
    std::fs::rename(&partial, target).map_err(failed)
}

/// Removes every other edition.
fn prune(folder: &Path, keep: &Path) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for path in entries.filter_map(|e| e.ok().map(|e| e.path())) {
        let ours = path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.starts_with(PREFIX));
        if ours && path != keep {
            let _ = std::fs::remove_file(path);
        }
    }
}
