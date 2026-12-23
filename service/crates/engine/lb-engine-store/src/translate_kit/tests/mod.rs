//! Chromium's pack table, how tags find packs, a refresh against a loopback update server,
//! and (ignored) Google's server; [`host`]: the store and a host's folder on made-up packages.

mod host;

use std::collections::BTreeSet;

use super::*;
use crate::component::test_server::{Served, package_with, update_server};
use crate::component::{Requester, UPDATE_URL};

fn scratch(name: &str) -> PathBuf {
    let folder =
        std::env::temp_dir().join(format!("lb-translate-kit-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    folder
}

fn folder_of(tag: &str) -> Option<&'static str> {
    pack_of(tag).map(|pack| pack.folder)
}

#[test]
fn the_table_is_chromiums() {
    let app_ids: BTreeSet<&str> = PACKS.iter().map(|p| p.app_id).collect();
    let folders: BTreeSet<&str> = PACKS.iter().map(|p| p.folder).collect();
    assert_eq!((app_ids.len(), folders.len()), (38, 38));
    for pack in PACKS {
        let pair = if pack.language < "en" {
            format!("{}_en", pack.language)
        } else {
            format!("en_{}", pack.language)
        };
        assert_eq!(pack.folder, pair, "GetPackageInstallDirName");
        assert!(pack.app_id.len() == 32 && pack.app_id.bytes().all(|b| (b'a'..=b'p').contains(&b)));
    }
    assert_eq!(
        by_folder("en_es").map(|p| p.app_id),
        Some("gdlnbajieokkmdlodloaihlkadfnhngo")
    );
    assert_eq!(by_folder("es_en"), None);
}

#[test]
fn tags_find_packs_as_chrome_reads_them() {
    let cases = [
        ("en-US", None),
        ("en", None),
        ("es-419", Some("en_es")),
        ("ru-RU", Some("en_ru")),
        ("de", Some("de_en")),
        ("pt-BR", Some("en_pt")),
        ("he-IL", Some("en_iw")),
        ("he", Some("en_iw")),
        ("zh-CN", Some("en_zh")),
        ("zh", Some("en_zh")),
        ("zh-TW", Some("en_zh-Hant")),
        ("zh-Hant-HK", Some("en_zh-Hant")),
        ("zh-Hant-MO", Some("en_zh-Hant")),
        ("zh-SG", Some("en_zh")),
        ("nb-NO", None),
        ("kk-KZ", None),
    ];
    for (tag, folder) in cases {
        assert_eq!(folder_of(tag), folder, "{tag}");
    }
    let folders: Vec<&str> = wanted(["ru-RU", "ru", "en-US", "de", "es-ES"])
        .iter()
        .map(|p| p.folder)
        .collect();
    assert_eq!(folders, ["en_es", "en_fr", "en_ru", "de_en"]);
}

fn library(version: &str) -> Vec<u8> {
    package_with(
        version,
        &[("TranslateKitFiles/libtranslatekit.dll", b"kit")],
    )
}

fn language_pack(version: &str, pair: &str) -> Vec<u8> {
    let (a, b) = pair.split_once('_').expect("a pair");
    let files = [
        format!("{pair}_dictionary/dict.dat"),
        format!("{pair}_nmt/model.bin"),
        format!("{b}_{a}_nmt/model.bin"),
    ];
    let entries: Vec<(&str, &[u8])> = files
        .iter()
        .map(|f| (f.as_str(), b"pack".as_slice()))
        .collect();
    package_with(version, &entries)
}

fn pack(folder: &str) -> &'static Pack {
    by_folder(folder).expect("a pack")
}

fn requester() -> Requester {
    Requester {
        chrome_version: "159.0.8154.58".into(),
        os_build: Some("26200".into()),
    }
}

#[tokio::test]
async fn the_library_and_a_pack_come_by_their_own_ids() {
    let work = scratch("refresh");
    let store = TranslateKitStore::new(&work);
    let served = |app_id: &str, version: &str, package: Vec<u8>| Served {
        app_id: app_id.into(),
        version: version.into(),
        package,
        ..Served::default()
    };
    let url = update_server(vec![
        served(LIBRARY_APP_ID, "2025.11.24.0", library("2025.11.24.0")),
        served(
            pack("en_fr").app_id,
            "2024.10.8.1",
            language_pack("2024.10.8.1", "en_fr"),
        ),
    ])
    .await;
    let library = store
        .library()
        .refresh(&url, &requester())
        .await
        .expect("the library");
    assert_eq!(library.as_deref(), Some("2025.11.24.0"));
    let french = store
        .pack(pack("en_fr"))
        .refresh(&url, &requester())
        .await
        .expect("en_fr");
    assert_eq!(french.as_deref(), Some("2024.10.8.1"));
    let missing = store
        .pack(pack("en_ja"))
        .refresh(&url, &requester())
        .await
        .err();
    assert!(missing.is_some_and(|e| e.message.starts_with("TranslateKit language pack en_ja: ")));
    let models = store.installed().expect("installed");
    assert_eq!(models.packs.len(), 1);
    let _ = std::fs::remove_dir_all(&work);
}

/// Google's server: `cargo test -p lb-engine-store translate_kit -- --ignored` (about 80 MB).
#[tokio::test]
#[ignore = "downloads TranslateKit and the en_es pack from Google"]
async fn google_serves_translate_kit() {
    let work = scratch("google");
    let store = TranslateKitStore::new(&work);
    store
        .library()
        .refresh(UPDATE_URL, &requester())
        .await
        .expect("the library");
    store
        .pack(pack("en_es"))
        .refresh(UPDATE_URL, &requester())
        .await
        .expect("en_es");
    let models = store.installed().expect("installed");
    let library = &models.library.folder;
    assert!(
        library.join("TranslateKitFiles").is_dir(),
        "{}",
        library.display()
    );
    let (_, en_es) = &models.packs[0];
    for sub in ["en_es_dictionary", "en_es_nmt", "es_en_nmt"] {
        assert!(en_es.folder.join(sub).is_dir(), "{sub}");
    }
    store.remove();
}
