//! A file per running host (`<data>/hosts/<host id>.json`: process id and executable). Job objects end hosts with
//! the service; these files let a new service end hosts a crashed one could have left (safety net).

use std::path::{Path, PathBuf};

use lb_store::StoreLayout;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct PidFile {
    pid: u32,
    executable: PathBuf,
}

fn folder(layout: &StoreLayout) -> PathBuf {
    layout.root().join("hosts")
}

/// Records a running host.
pub(crate) fn write(
    layout: &StoreLayout,
    host_id: &str,
    pid: u32,
    executable: &Path,
) -> std::io::Result<()> {
    std::fs::create_dir_all(folder(layout))?;
    let text = serde_json::to_vec(&PidFile {
        pid,
        executable: executable.to_path_buf(),
    })
    .unwrap_or_default();
    std::fs::write(folder(layout).join(format!("{host_id}.json")), text)
}

/// Forgets a host that ended.
pub(crate) fn remove(layout: &StoreLayout, host_id: &str) {
    let _ = std::fs::remove_file(folder(layout).join(format!("{host_id}.json")));
}

/// Ends the hosts listed by an earlier run (only processes whose executable still matches); returns how many.
pub fn cleanup_orphans(layout: &StoreLayout) -> usize {
    let mut ended = 0;
    let Ok(entries) = std::fs::read_dir(folder(layout)) else {
        return 0;
    };
    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        if let Some(file) = std::fs::read(&path)
            .ok()
            .and_then(|b| serde_json::from_slice::<PidFile>(&b).ok())
            && lb_platform::process_check::terminate_if_image(file.pid, &file.executable)
                .unwrap_or(false)
        {
            ended += 1;
        }
        let _ = std::fs::remove_file(path);
    }
    ended
}
