//! Takes an unpacked extension from a folder of the computer.

use std::fs::File;
use std::path::Path;

use crate::error::{ExtensionError, ExtensionProblem, ExtensionResult};
use crate::tree::{Writer, litter};

/// Copies the extension in `folder` into the empty folder `target`. A link is refused: what it points to would not
/// travel with the profile.
pub fn take(folder: &Path, target: &Path) -> ExtensionResult<()> {
    let mut writer = Writer::into(target);
    let mut open = vec![String::new()];
    while let Some(inside) = open.pop() {
        let entries =
            std::fs::read_dir(folder.join(&inside)).map_err(|e| unreadable(&inside, &e))?;
        for entry in entries {
            let entry = entry.map_err(|e| unreadable(&inside, &e))?;
            let name = entry.file_name();
            let Some(name) = name.to_str() else {
                return Err(refused(format!(
                    "{name:?} is not a name a package may have"
                )));
            };
            let path = if inside.is_empty() {
                name.to_string()
            } else {
                format!("{inside}/{name}")
            };
            if litter(&path) {
                continue;
            }
            let kind = entry.file_type().map_err(|e| unreadable(&path, &e))?;
            if kind.is_symlink() {
                return Err(refused(format!("{path} is a link")));
            }
            if kind.is_dir() {
                open.push(path);
            } else {
                let mut file = File::open(entry.path()).map_err(|e| unreadable(&path, &e))?;
                let size = file.metadata().map_err(|e| unreadable(&path, &e))?.len();
                writer.write(&path, size, &mut file)?;
            }
        }
    }
    Ok(())
}

fn refused(message: String) -> ExtensionError {
    ExtensionError::new(ExtensionProblem::Entry, message)
}

fn unreadable(path: &str, error: &std::io::Error) -> ExtensionError {
    let what = if path.is_empty() {
        "the extension's folder"
    } else {
        path
    };
    ExtensionError::io(what, error)
}
