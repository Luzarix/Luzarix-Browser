//! What a package may hold, whatever it comes from: names that stay inside, no two files a case-insensitive disk
//! would merge, no programs, limits.

use std::collections::HashSet;
use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use lb_transfer::paths::safe_relative;

use crate::error::{ExtensionError, ExtensionProblem, ExtensionResult};

/// Most bytes of a `.crx` or `.zip` file.
pub const MAX_ARCHIVE: u64 = 256 << 20;

/// Most bytes of a package's files together.
pub const MAX_UNPACKED: u64 = 512 << 20;

/// Most files of a package.
pub const MAX_FILES: usize = 10_000;

/// Longest path of a file inside a package.
pub const MAX_PATH: usize = 240;

/// The manifest's name.
pub const MANIFEST: &str = "manifest.json";

/// What tools and systems leave behind and no extension needs.
const LITTER: [&str; 8] = [
    "__MACOSX",
    ".DS_Store",
    "Thumbs.db",
    "desktop.ini",
    ".git",
    ".svn",
    ".hg",
    ".idea",
];

/// Whether a `/`-separated path is not part of the extension.
pub(crate) fn litter(path: &str) -> bool {
    path.split('/').any(|part| LITTER.contains(&part))
}

/// Writes the files of one package below a folder.
#[derive(Debug)]
pub(crate) struct Writer {
    root: PathBuf,
    seen: HashSet<String>,
    bytes: u64,
}

impl Writer {
    /// A writer into the empty folder `root`.
    pub(crate) fn into(root: &Path) -> Writer {
        Writer {
            root: root.to_path_buf(),
            seen: HashSet::new(),
            bytes: 0,
        }
    }

    /// Writes the file `path` of `size` bytes.
    pub(crate) fn write(
        &mut self,
        path: &str,
        size: u64,
        content: &mut dyn Read,
    ) -> ExtensionResult<()> {
        self.admit(path, size)?;
        let target = self.root.join(path);
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|e| ExtensionError::io(path, &e))?;
        }
        let mut file = File::create(&target).map_err(|e| ExtensionError::io(path, &e))?;
        let written =
            io::copy(&mut content.take(size + 1), &mut file).map_err(|e| match e.kind() {
                io::ErrorKind::StorageFull => ExtensionError::io(path, &e),
                _ => {
                    ExtensionError::new(ExtensionProblem::Archive, format!("{path} is broken: {e}"))
                }
            })?;
        if written != size {
            return Err(ExtensionError::new(
                ExtensionProblem::Archive,
                format!("{path} is not the size it declares"),
            ));
        }
        Ok(())
    }

    fn admit(&mut self, path: &str, size: u64) -> ExtensionResult<()> {
        let entry = |message: String| ExtensionError::new(ExtensionProblem::Entry, message);
        if !safe_relative(path) {
            return Err(entry(format!("{path:?} is not a name a package may have")));
        }
        if path.len() > MAX_PATH {
            return Err(entry(format!("{path:?} is too long")));
        }
        let lower = path.to_lowercase();
        if [".exe", ".dll", ".bat", ".cmd"]
            .iter()
            .any(|end| lower.ends_with(end))
        {
            return Err(entry(format!("{path} is a program")));
        }
        if !self.seen.insert(lower) {
            return Err(entry(format!("{path} is there twice")));
        }
        self.bytes = self.bytes.saturating_add(size);
        if self.seen.len() > MAX_FILES || self.bytes > MAX_UNPACKED {
            return Err(ExtensionError::new(
                ExtensionProblem::Limits,
                "the extension has more than 10,000 files or 512 MiB",
            ));
        }
        Ok(())
    }
}

/// Files below `root` as `/`-separated paths, sorted; links are not followed and not listed.
pub fn files_of(root: &Path) -> io::Result<Vec<String>> {
    let mut found = Vec::new();
    let mut open = vec![String::new()];
    while let Some(folder) = open.pop() {
        for entry in std::fs::read_dir(root.join(&folder))? {
            let entry = entry?;
            let Ok(name) = entry.file_name().into_string() else {
                continue;
            };
            let path = if folder.is_empty() {
                name
            } else {
                format!("{folder}/{name}")
            };
            let kind = entry.file_type()?;
            if kind.is_dir() {
                open.push(path);
            } else if kind.is_file() {
                found.push(path);
            }
        }
    }
    found.sort();
    Ok(found)
}

/// Copies the files of the package folder `from` into `to`.
pub(crate) fn copy(from: &Path, to: &Path) -> ExtensionResult<()> {
    let failed = |e: io::Error| ExtensionError::io("the extension's files", &e);
    for path in files_of(from).map_err(failed)? {
        let target = to.join(&path);
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(failed)?;
        }
        std::fs::copy(from.join(&path), target).map_err(failed)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hostile_and_doubled_names_are_refused() {
        let folder = std::env::temp_dir().join(format!("lb-tree-{}", uuid::Uuid::new_v4()));
        let mut writer = Writer::into(&folder);
        let mut write = |path: &str, size: u64| {
            writer
                .write(path, size, &mut b"abc".as_slice())
                .map_err(|e| e.problem)
        };
        assert_eq!(write("a/b.js", 3), Ok(()));
        for bad in ["../x", "/x", "c:/x", "a\\b", "nul.js", "x.EXE", "A/B.js"] {
            assert_eq!(write(bad, 3), Err(ExtensionProblem::Entry), "{bad}");
        }
        assert_eq!(write("short", 4), Err(ExtensionProblem::Archive));
        assert_eq!(write("long", 2), Err(ExtensionProblem::Archive));
        assert_eq!(write("bomb", MAX_UNPACKED), Err(ExtensionProblem::Limits));
        assert_eq!(
            std::fs::read(folder.join("a/b.js")).ok(),
            Some(b"abc".to_vec())
        );
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn litter_is_known_anywhere_in_a_path() {
        assert!(litter("__MACOSX/a/._x") && litter("lib/.DS_Store") && litter(".git/config"));
        assert!(!litter("lib/git.js"));
    }
}
