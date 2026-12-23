//! Google's Widevine CDM for the engines (plan §16.4). It is never shipped with Luzarix Browser: the service fetches
//! it from Google's component update server as a [`component`](crate::component) and keeps it unpacked as
//! `<data>/components/WidevineCdm/<version>/`; [`place`] gives a host its own copy, `<host>/WidevineCdm/<version>/`,
//! where the engine's Widevine component installer registers it at start.

use std::path::{Path, PathBuf};

use crate::component::{Component, ComponentStore};
pub use crate::component::{Installed, Requester, UPDATE_URL};

/// Chromium's app id of the Widevine CDM component.
pub const APP_ID: &str = "oimompecagnajdejgnnjijobebaeigek";

/// Most bytes of a CDM package.
pub const MAX_PACKAGE: usize = 64 << 20;

/// The folder of the CDM inside a host's user data folder.
pub const HOST_FOLDER: &str = "WidevineCdm";

/// The service's CDM folder, `<data>/components/WidevineCdm`.
pub fn store(root: impl Into<PathBuf>) -> ComponentStore {
    let component = Component {
        app_id: APP_ID,
        name: "Widevine".into(),
        max_package: MAX_PACKAGE,
    };
    ComponentStore::new(root, component)
}

/// Gives the host folder `host_data` the CDM `installed`, or takes it away (`None`). Returns whether the host has it.
pub fn place(installed: Option<&Installed>, host_data: &Path) -> std::io::Result<bool> {
    crate::component::place(installed, &host_data.join(HOST_FOLDER))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Google's server: `cargo test -p lb-engine-store widevine -- --ignored`.
    #[tokio::test]
    #[ignore = "downloads the CDM from Google"]
    async fn google_serves_the_cdm() {
        let root = std::env::temp_dir().join(format!("lb-widevine-google-{}", std::process::id()));
        let store = store(&root);
        store.remove();
        let requester = Requester {
            chrome_version: "159.0.8154.58".into(),
            os_build: Some("26200".into()),
        };
        let version = store.refresh(UPDATE_URL, &requester).await.expect("a CDM");
        let installed = store.installed().expect("installed");
        assert_eq!(version.as_deref(), Some(installed.version.as_str()));
        assert!(installed.folder.join("manifest.json").is_file());
        assert_eq!(store.refresh(UPDATE_URL, &requester).await.ok(), Some(None));
        store.remove();
    }
}
