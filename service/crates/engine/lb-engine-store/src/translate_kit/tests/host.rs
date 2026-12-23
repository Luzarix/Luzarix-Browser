//! The store's packs and what a host's folder gets of them, on made-up packages.

use std::collections::BTreeSet;
use std::path::Path;

use super::super::*;
use super::{language_pack, library, pack, scratch};

fn placed(host: &Path) -> BTreeSet<String> {
    let models = host.join(HOST_FOLDER).join("models");
    std::fs::read_dir(models)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect()
}

#[test]
fn a_host_gets_the_library_and_the_packs() {
    let work = scratch("place");
    let store = TranslateKitStore::new(work.join("service"));
    let host = work.join("host");
    store
        .pack(pack("en_es"))
        .install("2024.9.9.1", &language_pack("2024.9.9.1", "en_es"))
        .expect("en_es");
    assert_eq!(
        store.installed(),
        None,
        "packs without the library are of no use"
    );
    store
        .library()
        .install("2025.11.24.0", &library("2025.11.24.0"))
        .expect("library");
    store
        .pack(pack("en_ru"))
        .install("2024.10.8.1", &language_pack("2024.10.8.1", "en_ru"))
        .expect("en_ru");
    let models = store.installed().expect("installed");
    assert_eq!(models.library.version, "2025.11.24.0");
    assert_eq!(
        models
            .packs
            .iter()
            .map(|(p, _)| p.folder)
            .collect::<Vec<_>>(),
        ["en_es", "en_ru"]
    );
    assert!(place(Some(&models), &host).expect("placed"));
    let kit = host.join("TranslateKit");
    assert!(
        kit.join("lib/2025.11.24.0/TranslateKitFiles/libtranslatekit.dll")
            .is_file()
    );
    assert!(
        kit.join("models/en_es/2024.9.9.1/es_en_nmt/model.bin")
            .is_file()
    );
    assert!(kit.join("models/en_ru/2024.10.8.1/manifest.json").is_file());
    store.keep_packs(&[pack("en_es")]);
    let fewer = store.installed().expect("installed");
    assert!(place(Some(&fewer), &host).expect("placed again"));
    assert_eq!(placed(&host), BTreeSet::from(["en_es".to_string()]));
    assert!(!place(None, &host).expect("taken away"));
    assert!(placed(&host).is_empty());
    assert!(!kit.join("lib/2025.11.24.0").exists());
    store.remove();
    assert_eq!(store.installed(), None);
    let _ = std::fs::remove_dir_all(&work);
}

#[test]
fn a_running_host_only_gets_what_it_lacks() {
    let work = scratch("add");
    let store = TranslateKitStore::new(work.join("service"));
    let host = work.join("host");
    store
        .library()
        .install("2025.11.24.0", &library("2025.11.24.0"))
        .expect("library");
    store
        .pack(pack("en_es"))
        .install("2024.9.9.1", &language_pack("2024.9.9.1", "en_es"))
        .expect("en_es");
    place(store.installed().as_ref(), &host).expect("placed");
    store
        .pack(pack("en_es"))
        .install("2024.9.9.2", &language_pack("2024.9.9.2", "en_es"))
        .expect("a newer en_es");
    store
        .pack(pack("en_ru"))
        .install("2024.10.8.1", &language_pack("2024.10.8.1", "en_ru"))
        .expect("en_ru");
    add(&store.installed().expect("installed"), &host).expect("added");
    let models = host.join(HOST_FOLDER).join("models");
    assert!(models.join("en_ru/2024.10.8.1/manifest.json").is_file());
    assert!(
        models.join("en_es/2024.9.9.1/manifest.json").is_file(),
        "the pack in use stays"
    );
    assert!(!models.join("en_es/2024.9.9.2").exists());
    let _ = std::fs::remove_dir_all(&work);
}
