//! The manager's own preferences: `manager.json` in the data folder of the service, so that a manager with a data
//! folder of its own (`LB_DATA_DIR`) keeps them apart too.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

const FILE: &str = "manager.json";

/// What happens with a newer version.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UpdateMode {
    /// Downloaded at once, installed when the manager closes.
    #[default]
    Auto,
    /// Shown; the person downloads it.
    Ask,
    /// Never looked for, except by hand.
    Off,
}

/// The preferences; a member the file lacks has its default.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    /// Updates of the program.
    pub updates: UpdateMode,
}

fn file() -> std::io::Result<PathBuf> {
    Ok(lb_platform::paths::data_dir()?.join(FILE))
}

fn read_from(path: &Path) -> Preferences {
    std::fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

fn write_to(path: &Path, preferences: Preferences) -> std::io::Result<()> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let part = path.with_extension("part");
    std::fs::write(&part, serde_json::to_vec_pretty(&preferences)?)?;
    std::fs::rename(&part, path)
}

/// The stored preferences; the defaults when there are none or they cannot be read.
pub fn read() -> Preferences {
    file().map(|path| read_from(&path)).unwrap_or_default()
}

/// Stores the preferences.
pub fn write(preferences: Preferences) -> std::io::Result<()> {
    write_to(&file()?, preferences)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preferences_are_kept_and_a_broken_file_means_the_defaults() {
        let folder = std::env::temp_dir().join(format!("lb-preferences-{}", std::process::id()));
        let path = folder.join(FILE);
        assert_eq!(read_from(&path).updates, UpdateMode::Auto);
        let ask = Preferences {
            updates: UpdateMode::Ask,
        };
        write_to(&path, ask).expect("written");
        assert_eq!(read_from(&path), ask);
        std::fs::write(&path, "{").expect("broken");
        assert_eq!(read_from(&path), Preferences::default());
        std::fs::remove_dir_all(&folder).expect("cleaned");
    }
}
