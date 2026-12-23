//! The store on made-up packages and a whole refresh against a loopback update server.

use super::test_server::{Served, package_with, update_server};
use super::*;

const APP_ID: &str = "oimompecagnajdejgnnjijobebaeigek";

fn scratch(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("lb-component-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    folder
}

fn store(root: &Path, max_package: usize) -> ComponentStore {
    let component = Component {
        app_id: APP_ID,
        name: "Widevine".into(),
        max_package,
    };
    ComponentStore::new(root, component)
}

/// A CRX3 package of a CDM whose manifest names `version`.
fn package(version: &str) -> Vec<u8> {
    package_with(
        version,
        &[("_platform_specific/win_x64/widevinecdm.dll", b"dll")],
    )
}

fn requester() -> Requester {
    Requester {
        chrome_version: "159.0.8154.58".into(),
        os_build: Some("26200".into()),
    }
}

#[test]
fn a_package_is_installed_and_replaces_the_older_one() {
    let root = scratch("install");
    let store = store(&root, 1 << 20);
    assert!(store.installed().is_none());
    assert!(store.due(Duration::from_secs(3600)));
    store
        .install("4.10.3000.0", &package("4.10.3000.0"))
        .expect("installed");
    let newer = store
        .install("4.10.3112.0", &package("4.10.3112.0"))
        .expect("installed");
    assert_eq!(store.installed(), Some(newer));
    assert!(!root.join("4.10.3000.0").exists());
    assert!(
        store
            .install("4.10.4000.0", &package("4.10.9999.0"))
            .is_err()
    );
    let refused = store.install("..", &package("..")).err();
    assert_eq!(
        refused.map(|e| e.message),
        Some("Widevine: not a version".to_string())
    );
    assert!(store.due(Duration::from_secs(3600)), "never checked");
    store.mark_checked();
    assert!(!store.due(Duration::from_secs(3600)));
    store.remove();
    assert!(!root.exists());
}

fn served(bytes: &[u8]) -> Served {
    Served {
        app_id: APP_ID.into(),
        version: "4.10.3112.0".into(),
        package: bytes.to_vec(),
        ..Served::default()
    }
}

async fn problem(store: &ComponentStore, served: Served) -> Option<UpdateProblem> {
    let url = update_server(vec![served]).await;
    store
        .refresh(&url, &requester())
        .await
        .err()
        .map(|e| e.problem)
}

#[tokio::test]
async fn a_refresh_fetches_checks_and_installs() {
    let root = scratch("refresh");
    let store = store(&root, 1 << 20);
    let bytes = package("4.10.3112.0");
    let closed = Served {
        codebase: Some("http://127.0.0.1:9/".into()),
        ..served(&bytes)
    };
    assert_eq!(
        problem(&store, closed).await,
        Some(UpdateProblem::Network),
        "the package address is closed"
    );
    let good = update_server(vec![served(&bytes)]).await;
    let fresh = store.refresh(&good, &requester()).await.expect("refreshed");
    assert_eq!(fresh.as_deref(), Some("4.10.3112.0"));
    assert!(!store.due(Duration::from_secs(3600)));
    let again = store.refresh(&good, &requester()).await.expect("checked");
    assert_eq!(again, None, "the installed version is the newest");
    store.remove_others(None);
    let tampered = Served {
        hash: Some("0".repeat(64)),
        ..served(&bytes)
    };
    assert_eq!(problem(&store, tampered).await, Some(UpdateProblem::Hash));
    let unknown = Served {
        app_id: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into(),
        ..served(&bytes)
    };
    assert_eq!(
        problem(&store, unknown).await,
        Some(UpdateProblem::NotFound)
    );
    let small = self::store(&root, 64);
    assert_eq!(
        problem(&small, served(&bytes)).await,
        Some(UpdateProblem::Hash)
    );
    let _ = std::fs::remove_dir_all(&root);
}
