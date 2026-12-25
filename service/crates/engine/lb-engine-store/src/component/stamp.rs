//! When a component's folder was last checked against the update server: the time of its file `checked`.

use std::path::Path;
use std::time::{Duration, SystemTime};

const FILE: &str = "checked";

/// Whether the last successful check of `folder` is older than `interval` (or there was none).
pub fn older_than(folder: &Path, interval: Duration) -> bool {
    let checked = std::fs::metadata(folder.join(FILE)).and_then(|about| about.modified());
    checked.map_or(true, |at| {
        SystemTime::now().duration_since(at).unwrap_or_default() >= interval
    })
}

/// Notes a successful check of `folder` now.
pub fn mark(folder: &Path) {
    let _ = std::fs::write(folder.join(FILE), b"");
}
