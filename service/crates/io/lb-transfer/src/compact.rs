//! SQLite files travel without free pages and with their write-ahead log folded in (`VACUUM INTO`): every record stays,
//! only empty space goes. A database without free pages and without a log travels byte for byte, like every other file.

use std::fs::File;
use std::io::Read;
use std::path::Path;

const SQLITE_MAGIC: &[u8; 16] = b"SQLite format 3\0";

fn is_sqlite(path: &Path) -> bool {
    let mut head = [0u8; 16];
    File::open(path)
        .and_then(|mut file| file.read_exact(&mut head))
        .is_ok_and(|()| &head == SQLITE_MAGIC)
}

fn sidecar(path: &Path, suffix: &str) -> std::path::PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    name.into()
}

fn needs_compaction(path: &Path, connection: &rusqlite::Connection) -> bool {
    let log = std::fs::metadata(sidecar(path, "-wal")).is_ok_and(|m| m.len() > 0);
    let free: i64 = connection
        .query_row("PRAGMA freelist_count", [], |row| row.get(0))
        .unwrap_or(0);
    log || free > 0
}

/// Whether `source` is a SQLite database with something to leave out; its compact copy is `target` then (which must not
/// exist, in an existing folder).
pub fn compacted(source: &Path, target: &Path) -> std::io::Result<bool> {
    if is_sqlite(source) {
        let flags =
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY | rusqlite::OpenFlags::SQLITE_OPEN_NO_MUTEX;
        if let Ok(connection) = rusqlite::Connection::open_with_flags(source, flags)
            && needs_compaction(source, &connection)
        {
            let into = target.to_string_lossy().into_owned();
            // The copy lives in the scratch folder for the seconds of the export: it need not reach the disk.
            connection
                .execute_batch("PRAGMA synchronous = OFF")
                .and_then(|()| connection.execute("VACUUM INTO ?1", [into]))
                .map_err(|e| std::io::Error::other(format!("{}: {e}", source.display())))?;
            return Ok(true);
        }
    }
    Ok(false)
}
