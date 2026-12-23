//! What earlier updates leave behind.

use std::path::Path;

/// Deletes the installers of earlier updates: the updater leaves each in a temporary folder of its own.
pub fn clear_installers(folder: &Path, program: &str) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let ours = name.to_str().is_some_and(|name| {
            name.strip_prefix(program)
                .is_some_and(|rest| rest.starts_with('-') && rest.contains("-updater-"))
        });
        if ours {
            // One that still runs stays until the next start.
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::clear_installers;

    #[test]
    fn only_folders_of_our_own_updates_are_cleared() {
        let folder = tempfile::tempdir().expect("a folder");
        let ours = folder.path().join("Luzarix Browser-0.2.0-updater-a1b2c3");
        let others = ["Other-0.2.0-updater-a1b2c3", "Luzarix Browser", "notes"];
        std::fs::create_dir(&ours).expect("a folder");
        std::fs::write(ours.join("installer.exe"), b"MZ").expect("a file");
        for name in others {
            std::fs::create_dir(folder.path().join(name)).expect("a folder");
        }
        clear_installers(folder.path(), "Luzarix Browser");
        assert!(!ours.exists());
        assert!(others.iter().all(|name| folder.path().join(name).exists()));
    }
}
