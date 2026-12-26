//! The keys of the sites that give out Private State Tokens (`fetch()` with `privateToken`), Amazon among them. A page
//! asks the browser for such a token, and a browser that does not know the site's keys refuses before anything is sent.
//! Chrome gets the list as a [`component`](crate::component) some minutes after its first start; the service keeps it as
//! `<data>/components/TrustTokenKeyCommitments/<version>/` and [`place`] gives a host its own copy,
//! `<host>/TrustTokenKeyCommitments/<version>/`, where the engine's component installer reads it at start.

use std::path::{Path, PathBuf};

use crate::component::{Component, ComponentStore, Installed};

/// Chromium's app id of the component.
pub const APP_ID: &str = "kiabhabjdbkjdpjbpigfodbdjmbglcoo";

/// Most bytes of its package (a few KB in 2026).
pub const MAX_PACKAGE: usize = 4 << 20;

/// The folder of the keys inside a host's user data folder.
pub const HOST_FOLDER: &str = "TrustTokenKeyCommitments";

/// The service's folder of the keys, `<data>/components/TrustTokenKeyCommitments`.
pub fn store(root: impl Into<PathBuf>) -> ComponentStore {
    let component = Component {
        app_id: APP_ID,
        name: "Trust token keys".into(),
        max_package: MAX_PACKAGE,
    };
    ComponentStore::new(root, component)
}

/// Gives the host folder `host_data` the keys `installed`, or takes them away (`None`). Returns whether the host has
/// them.
pub fn place(installed: Option<&Installed>, host_data: &Path) -> std::io::Result<bool> {
    crate::component::place(installed, &host_data.join(HOST_FOLDER))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::component::{Requester, UPDATE_URL};

    /// Google's server: `cargo test -p lb-engine-store trust_tokens -- --ignored`.
    #[tokio::test]
    #[ignore = "downloads the keys from Google"]
    async fn google_serves_the_keys() {
        let root = std::env::temp_dir().join(format!("lb-tokens-google-{}", std::process::id()));
        let store = store(&root);
        store.remove();
        let requester = Requester {
            chrome_version: "159.0.8154.113".into(),
            os_build: Some("26200".into()),
        };
        let version = store.refresh(UPDATE_URL, &requester).await.expect("keys");
        let installed = store.installed().expect("installed");
        assert_eq!(version.as_deref(), Some(installed.version.as_str()));
        let keys = std::fs::read(installed.folder.join("keys.json")).expect("the list");
        let list: serde_json::Value = serde_json::from_slice(&keys).expect("JSON");
        assert!(list.as_object().is_some_and(|sites| !sites.is_empty()));
        store.remove();
    }
}
