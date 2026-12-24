//! Sample packages in a folder that goes with the test.

#![allow(dead_code, unreachable_pub)]

use std::io::Write;
use std::path::{Path, PathBuf};

use lb_extensions::Library;
use lb_profile_schema::ProfileId;

/// A folder for one test, deleted at its end.
#[derive(Debug)]
pub struct Scratch(pub PathBuf);

impl Scratch {
    pub fn named(name: &str) -> Scratch {
        let folder = format!("lb-extensions-{name}-{}", uuid::Uuid::new_v4());
        let root = std::env::temp_dir().join(folder);
        std::fs::create_dir_all(&root).expect("scratch");
        Scratch(root)
    }

    pub fn library(&self) -> Library {
        Library::in_folder(self.0.join("library"))
    }

    pub fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }

    /// An unpacked extension with these files.
    pub fn folder(&self, name: &str, files: &[(&str, &[u8])]) -> PathBuf {
        let folder = self.path(name);
        for (path, bytes) in files {
            write(&folder.join(path), bytes);
        }
        folder
    }

    /// A zip with these entries.
    pub fn zip(&self, name: &str, files: &[(&str, &[u8])]) -> PathBuf {
        let path = self.path(name);
        let mut zip = zip::ZipWriter::new(std::fs::File::create(&path).expect("zip"));
        for (entry, bytes) in files {
            zip.start_file(*entry, zip::write::SimpleFileOptions::default())
                .expect("entry");
            zip.write_all(bytes).expect("write");
        }
        zip.finish().expect("finish");
        path
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub fn write(path: &Path, bytes: &[u8]) {
    std::fs::create_dir_all(path.parent().expect("a parent")).expect("folder");
    std::fs::write(path, bytes).expect("written");
}

/// A manifest of an extension without a key.
pub fn manifest(version: &str) -> Vec<u8> {
    format!(
        r#"{{
        // Comments are allowed, as in Chrome.
        "manifest_version": 3, "name": "__MSG_name__", "version": "{version}",
        "default_locale": "en", "icons": {{"16": "small.png", "128": "/large.png"}}
    }}"#
    )
    .into_bytes()
}

pub const MESSAGES: &[u8] = br#"{"name": {"message": "Sample notes"}}"#;
pub const SMALL: &[u8] = b"\x89PNG\r\n\x1a\nsmall";
pub const LARGE: &[u8] = b"\x89PNG\r\n\x1a\nlarge";

/// The files of the sample in `version`.
pub fn sample(manifest: &[u8]) -> Vec<(&'static str, &[u8])> {
    vec![
        ("manifest.json", manifest),
        ("_locales/en/messages.json", MESSAGES),
        ("small.png", SMALL),
        ("large.png", LARGE),
    ]
}

pub fn profile(last: u8) -> ProfileId {
    let mut bytes = [9u8; 16];
    bytes[15] = last;
    ProfileId(uuid::Uuid::from_bytes(bytes))
}
