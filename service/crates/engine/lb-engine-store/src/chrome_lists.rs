//! The lists Google keeps up to date for every Chrome between its versions, and that a page or a server can notice:
//! which keys belong to which site, which certificates are taken back, whose tokens a site may ask for. Chrome gets
//! each as a [`component`](crate::component) some minutes after its first start; the engine has no updater of its own,
//! so the service keeps them as `<data>/components/<folder>/<version>/` and [`Lists::place`] gives a host its own copy
//! under the same name, where the engine's component installer reads it at start.

use std::path::{Path, PathBuf};

use crate::component::{Component, ComponentStore};

/// One list of Chrome's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct List {
    /// Chromium's app id of the component.
    pub app_id: &'static str,
    /// Its name in messages.
    pub name: &'static str,
    /// Its folder, in the service's components and in a host's user data.
    pub folder: &'static str,
}

/// Every list the engines get (`docs/reference/engines.md` says what each is seen by).
pub const LISTS: [List; 5] = [
    List {
        app_id: "efniojlnjndmcbiieegkicadnoecjjef",
        name: "certificate rules",
        folder: "PKIMetadata",
    },
    List {
        app_id: "hfnkpimlhhgieaddgfemjhofmfblmnib",
        name: "revoked certificates",
        folder: "CertificateRevocation",
    },
    List {
        app_id: "kiabhabjdbkjdpjbpigfodbdjmbglcoo",
        name: "trust token keys",
        folder: "TrustTokenKeyCommitments",
    },
    List {
        app_id: "ggkkehgbnfjpeggfpleeakpidbkibbmn",
        name: "notification rules",
        folder: "Crowd Deny",
    },
    List {
        app_id: "laoigpblnllgcgjnjnllmfolckpjlhki",
        name: "sites that may play sound",
        folder: "MEIPreload",
    },
];

/// Most bytes of a package (the revoked certificates have about 8 MB in 2026).
pub const MAX_PACKAGE: usize = 64 << 20;

/// The service's folders of the lists.
#[derive(Debug, Clone)]
pub struct Lists(Vec<(List, ComponentStore)>);

impl Lists {
    /// The lists kept under `components` (`<data>/components`).
    pub fn new(components: &Path) -> Lists {
        let store = |list: List| {
            let component = Component {
                app_id: list.app_id,
                name: list.name.into(),
                max_package: MAX_PACKAGE,
            };
            ComponentStore::new(components.join(list.folder), component)
        };
        Lists(LISTS.map(|list| (list, store(list))).into())
    }

    /// Each list with its folder.
    pub fn each(&self) -> impl Iterator<Item = &(List, ComponentStore)> {
        self.0.iter()
    }

    /// Whether every list has been fetched.
    pub fn complete(&self) -> bool {
        self.each().all(|(_, store)| store.installed().is_some())
    }

    /// Gives the host folder `host_data` the newest of every list, or takes away one the service does not have. The
    /// lists that could not be laid there come back with the reason.
    pub fn place(&self, host_data: &Path) -> Vec<(&'static str, std::io::Error)> {
        let place = |(list, store): &(List, ComponentStore)| {
            let folder: PathBuf = host_data.join(list.folder);
            let placed = crate::component::place(store.installed().as_ref(), &folder);
            placed.err().map(|error| (list.name, error))
        };
        self.each().filter_map(place).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::component::{Requester, UPDATE_URL};

    /// What the engine's installer of each list looks for in its folder.
    const FILES: [&str; 4] = ["kp_pinslist.pb", "crl-set", "keys.json", "Preload Data"];

    /// Google's server: `cargo test -p lb-engine-store chrome_lists -- --ignored`.
    #[tokio::test]
    #[ignore = "downloads the lists from Google"]
    async fn google_serves_every_list() {
        let root = std::env::temp_dir().join(format!("lb-lists-google-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let requester = Requester {
            chrome_version: "159.0.8154.113".into(),
            os_build: Some("26200".into()),
        };
        let lists = Lists::new(&root);
        for ((list, store), file) in lists.each().zip(FILES) {
            let version = store
                .refresh(UPDATE_URL, &requester)
                .await
                .expect(list.name);
            let installed = store.installed().expect(list.name);
            assert_eq!(version.as_deref(), Some(installed.version.as_str()));
            assert!(
                installed.folder.join(file).is_file(),
                "{}: {file}",
                list.name
            );
        }
        assert!(lists.complete());
        let _ = std::fs::remove_dir_all(&root);
    }
}
