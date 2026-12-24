//! The Local Storage database of a fake profile: a run leaves overwritten records in its log, a compaction drops them.

use std::path::Path;

use lb_control::contexts::CompactResult;

const LOG: &str = "Default/Local Storage/leveldb/000003.log";
const CURRENT_RECORDS: usize = 1 << 10;
const OLD_RECORDS: usize = 16 << 10;

/// Adds the records of a run. A context of a bare contract test, without a profile folder, has no database.
pub(crate) fn grow(user_data: &Path) {
    let log = user_data.join(LOG);
    if user_data.parent().is_some_and(Path::is_dir)
        && let Some(folder) = log.parent()
    {
        let _ = std::fs::create_dir_all(folder);
        let _ = std::fs::write(log, vec![b'r'; CURRENT_RECORDS + OLD_RECORDS]);
    }
}

/// Drops the overwritten records.
pub(crate) fn compact(user_data: &Path) -> CompactResult {
    let log = user_data.join(LOG);
    let size = || std::fs::metadata(&log).map_or(0, |file| file.len());
    let before_bytes = size();
    if before_bytes > CURRENT_RECORDS as u64 {
        let _ = std::fs::write(&log, vec![b'r'; CURRENT_RECORDS]);
    }
    CompactResult {
        before_bytes,
        after_bytes: size(),
    }
}
