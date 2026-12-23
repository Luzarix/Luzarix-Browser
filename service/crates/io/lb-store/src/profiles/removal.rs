//! Removing a profile's folder, and what a removal or a replacement that broke off left behind.
//!
//! Windows lets nobody rename or remove a folder while a process has a file of it open: an engine that is closing, an
//! antivirus or the search indexer looking at a new file. That passes in a moment, so the removal waits for it.

use std::io;
use std::path::Path;
use std::time::{Duration, Instant};

use lb_profile_schema::ProfileId;

use crate::error::StoreResult;
use crate::layout::StoreLayout;

const REMOVING: &str = ".removing";
/// The folder a replaced profile waits in until the new one is in place.
pub(super) const REPLACED: &str = ".replaced";
const PATIENCE: Duration = Duration::from_secs(5);

/// Windows' answers while somebody has a file open: access denied, sharing violation, directory not empty.
const HELD: [i32; 3] = [5, 32, 145];

/// `action`, tried again for a while when somebody has the files open.
pub(super) fn patiently(mut action: impl FnMut() -> io::Result<()>) -> io::Result<()> {
    let until = Instant::now() + PATIENCE;
    loop {
        match action() {
            Err(error)
                if cfg!(windows)
                    && error
                        .raw_os_error()
                        .is_some_and(|code| HELD.contains(&code))
                    && Instant::now() < until =>
            {
                std::thread::sleep(Duration::from_millis(100));
            }
            other => return other,
        }
    }
}

/// Removes the profile's folder and the engine's own folder of its runs. The profile is gone with the rename; files
/// somebody still holds after it go at the service's next start.
pub(super) fn remove_profile(layout: &StoreLayout, id: &ProfileId) -> StoreResult<()> {
    let folder = layout.profile(id);
    let removed = folder.with_file_name(format!("{}{REMOVING}", id.0));
    patiently(|| std::fs::rename(&folder, &removed))?;
    let _ = patiently(|| std::fs::remove_dir_all(&removed));
    let host = layout.host_data(id);
    if host.exists() {
        let _ = patiently(|| std::fs::remove_dir_all(&host));
    }
    Ok(())
}

/// Ends what a stop of the service interrupted: a removed profile goes, a replaced one whose successor never came
/// returns.
pub(super) fn finish_interrupted(profiles: &Path) -> io::Result<()> {
    for entry in std::fs::read_dir(profiles)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if let Some(id) = name.strip_suffix(REPLACED)
            && !profiles.join(id).exists()
        {
            std::fs::rename(entry.path(), profiles.join(id))?;
        } else if name.ends_with(REMOVING) || name.ends_with(REPLACED) {
            let path = entry.path();
            std::thread::spawn(move || std::fs::remove_dir_all(path));
        }
    }
    Ok(())
}
