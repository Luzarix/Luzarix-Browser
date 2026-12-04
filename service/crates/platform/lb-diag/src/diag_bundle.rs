//! The diagnostic bundle: one zip with the logs, versions, settings without secrets and the results of the last
//! checks. Every text entry passes [`redact`](crate::redact::redact) before it is written.

use std::fs::File;
use std::io::{self, Write};
use std::path::Path;

use zip::ZipWriter;
use zip::write::SimpleFileOptions;

use crate::redact::redact;

/// A diagnostic bundle being written.
#[derive(Debug)]
pub struct DiagBundle {
    zip: ZipWriter<File>,
}

impl DiagBundle {
    /// Creates the zip at `path`.
    pub fn create(path: &Path) -> io::Result<DiagBundle> {
        Ok(DiagBundle {
            zip: ZipWriter::new(File::create(path)?),
        })
    }

    /// Adds a text entry (redacted).
    pub fn add_text(&mut self, name: &str, text: &str) -> io::Result<()> {
        self.zip
            .start_file(name, SimpleFileOptions::default())
            .map_err(io::Error::other)?;
        self.zip.write_all(redact(text).as_bytes())
    }

    /// Adds every `*.log` file of `dir` under `logs/` (redacted; unreadable files are skipped).
    pub fn add_logs(&mut self, dir: &Path) -> io::Result<usize> {
        let mut added = 0;
        let mut entries: Vec<_> = std::fs::read_dir(dir)?
            .filter_map(Result::ok)
            .map(|e| e.path())
            .collect();
        entries.sort();
        for path in entries
            .into_iter()
            .filter(|p| p.extension().is_some_and(|e| e == "log"))
        {
            if let Ok(text) = std::fs::read_to_string(&path) {
                let name = path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                self.add_text(&format!("logs/{name}"), &text)?;
                added += 1;
            }
        }
        Ok(added)
    }

    /// Finishes the zip.
    pub fn finish(self) -> io::Result<()> {
        self.zip.finish().map_err(io::Error::other)?;
        Ok(())
    }
}
