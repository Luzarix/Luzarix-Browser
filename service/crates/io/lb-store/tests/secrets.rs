//! Secrets and proxies: protected at rest, values only through Secret.

#![cfg(windows)]

mod support;

use lb_diag::Secret;
use lb_profile_schema::ProfileId;
use lb_store::StoreLayout;
use lb_store::proxies::{ProxyRecord, ProxyStore};
use lb_store::secrets::SecretStore;
use support::scratch;

#[test]
fn profile_keys_and_passwords_are_protected_at_rest() {
    let layout = StoreLayout::new(scratch("secrets"));
    let secrets = SecretStore::new(layout.clone());
    let id = ProfileId(uuid::Uuid::new_v4());
    let key = secrets.profile_key(&id).expect("new key");
    assert_eq!(
        secrets.profile_key(&id).expect("same key").expose(),
        key.expose()
    );
    secrets
        .set_proxy_password("p1", Some(&Secret::new("hunter2".into())))
        .expect("password");
    let raw = std::fs::read(layout.secrets()).expect("secrets.bin");
    assert!(!raw.windows(7).any(|w| w == b"hunter2"));
    assert_eq!(
        secrets
            .proxy_password("p1")
            .expect("read")
            .expect("set")
            .expose(),
        "hunter2"
    );
    secrets.set_proxy_password("p1", None).expect("remove");
    assert!(secrets.proxy_password("p1").expect("read").is_none());
}

#[test]
fn proxies_round_trip_without_passwords() {
    let store = ProxyStore::new(StoreLayout::new(scratch("proxies")));
    let id = uuid::Uuid::new_v4();
    let record = ProxyRecord {
        id,
        name: Some("DE-1".into()),
        protocol: "socks5".into(),
        host: "203.0.113.5".into(),
        port: 1080,
        username: Some("ann".into()),
        tags: vec!["de".into()],
        rotate_url: None,
        last_check: None,
    };
    store.put(record.clone()).expect("put");
    assert_eq!(store.all().expect("all"), vec![record]);
    store.remove(id).expect("remove");
    assert!(store.all().expect("all").is_empty());
}

#[test]
fn profiles_that_start_together_keep_every_key() {
    let layout = StoreLayout::new(scratch("secrets-together"));
    let secrets = std::sync::Arc::new(SecretStore::new(layout.clone()));
    let ids: Vec<ProfileId> = (0..50).map(|_| ProfileId(uuid::Uuid::new_v4())).collect();
    let keys: Vec<[u8; 32]> = std::thread::scope(|scope| {
        let workers: Vec<_> = ids
            .iter()
            .map(|id| {
                let secrets = secrets.clone();
                scope.spawn(move || *secrets.profile_key(id).expect("a key").expose())
            })
            .collect();
        workers
            .into_iter()
            .map(|w| w.join().expect("worker"))
            .collect()
    });
    let reopened = SecretStore::new(layout);
    for (id, key) in ids.iter().zip(&keys) {
        assert_eq!(
            reopened.profile_key(id).expect("stored key").expose(),
            key,
            "the key a profile was given is the key it keeps"
        );
    }
}

#[test]
fn a_damaged_file_costs_only_the_last_change() {
    let layout = StoreLayout::new(scratch("secrets-damaged"));
    let secrets = SecretStore::new(layout.clone());
    let id = ProfileId(uuid::Uuid::new_v4());
    let key = secrets.profile_key(&id).expect("new key");
    secrets
        .set_proxy_password("p1", Some(&Secret::new("hunter2".into())))
        .expect("password");
    std::fs::write(layout.secrets(), [0; 64]).expect("damage");
    assert_eq!(
        secrets.profile_key(&id).expect("the key is kept").expose(),
        key.expose()
    );
}

/// Whether the user of this computer is needed to read the file.
fn is_protected(layout: &StoreLayout) -> bool {
    let raw = std::fs::read(layout.secrets()).expect("secrets.bin");
    let previous = std::fs::read(layout.secrets().with_extension("bin.prev")).expect("its copy");
    assert_eq!(raw, previous, "both copies are of one kind");
    !raw.starts_with(b"luzarix-browser/secrets/portable/1\n")
}

#[test]
fn a_portable_folder_opens_anywhere_and_data_moved_out_of_it_are_protected_again() {
    let folder = scratch("secrets-portable");
    let (installed, portable) = (
        StoreLayout::new(&folder),
        StoreLayout::portable(folder.clone()),
    );
    let id = ProfileId(uuid::Uuid::new_v4());
    let secrets = SecretStore::new(installed.clone());
    secrets.settle().expect("nothing to settle yet");
    let key = secrets.profile_key(&id).expect("new key");
    assert!(is_protected(&installed));

    let carried = SecretStore::new(portable.clone());
    carried.settle().expect("moved into a portable folder");
    assert!(!is_protected(&portable));
    assert_eq!(
        carried.profile_key(&id).expect("same key").expose(),
        key.expose()
    );

    let back = SecretStore::new(installed.clone());
    back.settle().expect("moved out again");
    assert!(is_protected(&installed));
    assert_eq!(
        back.profile_key(&id).expect("same key").expose(),
        key.expose()
    );
}
