//! Installed engines on disk: safe unpacking, development builds, the releases kept.

use std::collections::HashSet;
use std::io::Write;
use std::path::{Path, PathBuf};

use lb_api::methods::engines::choice::{EngineAlias, EngineChoice};
use lb_api::methods::engines::info::EngineChannel;
use lb_api::methods::service::settings::EnginePace;
use lb_engine_store::unpack::unpack;
use lb_engine_store::{ENGINE_EXECUTABLE, EngineInstall, EngineStore, Rollout, UpdateProblem};
use lb_formats::engine_manifest::WithdrawnRelease;
use lb_profile_schema::EngineVersion;
use time::OffsetDateTime;

fn scratch(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("lb-engine-store-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("scratch");
    root
}

fn zip_with(path: &Path, entries: &[(&str, &[u8])]) {
    let mut zip = zip::ZipWriter::new(std::fs::File::create(path).expect("zip"));
    for (name, bytes) in entries {
        zip.start_file(*name, zip::write::SimpleFileOptions::default())
            .expect("entry");
        zip.write_all(bytes).expect("write");
    }
    zip.finish().expect("finish");
}

#[test]
fn entries_outside_the_folder_are_refused() {
    let root = scratch("traversal");
    for name in ["../evil.txt", "/abs/evil.txt", "a/../../evil.txt"] {
        let archive = root.join("bad.zip");
        zip_with(&archive, &[("chrome.exe", b"x"), (name, b"evil")]);
        let target = root.join("target");
        let refused = unpack(&archive, &target).expect_err(name);
        assert_eq!(refused.problem, UpdateProblem::Archive, "{name}: {refused}");
        assert!(!root.join("evil.txt").exists() && !Path::new("/abs/evil.txt").exists());
    }
    let good = root.join("good.zip");
    zip_with(
        &good,
        &[("chrome.exe", b"x"), ("locales/en-US.pak", b"pak")],
    );
    assert_eq!(unpack(&good, &root.join("good")).expect("unpacks"), 4);
    assert_eq!(
        std::fs::read(root.join("good/locales/en-US.pak")).expect("file"),
        b"pak"
    );
}

#[test]
fn a_development_build_is_registered_where_it_was_built() {
    let root = scratch("dev");
    let build = root.join("out/Release");
    std::fs::create_dir_all(&build).expect("build dir");
    let store = EngineStore::new(root.join("engines"));
    assert_eq!(
        store.install_dev(&build).expect_err("no exe").problem,
        UpdateProblem::NotFound
    );
    std::fs::write(build.join(ENGINE_EXECUTABLE), b"exe").expect("exe");
    std::fs::write(build.join("158.0.8127.107.manifest"), b"<assembly/>").expect("manifest");
    let install = store.install_dev(&build).expect("registered");
    assert_eq!(install.version.0, "158.0.8127.107");
    let resolved = store
        .resolve(&EngineChoice::Alias(EngineAlias::Dev))
        .expect("dev");
    assert_eq!(resolved.executable, build.join(ENGINE_EXECUTABLE));
    store
        .remove(&install.version, EngineChannel::Dev)
        .expect("removed");
    assert!(
        build.join(ENGINE_EXECUTABLE).exists(),
        "the build itself stays"
    );
}

fn release(store: &EngineStore, version: &str) -> EngineInstall {
    let version = EngineVersion(version.into());
    let folder = store.folder_for(EngineChannel::Release, &version, Some(1));
    let install = EngineInstall {
        version,
        channel: EngineChannel::Release,
        executable: ENGINE_EXECUTABLE.into(),
        build: Some(1),
        installed_at: None,
        released_at: None,
        pace: None,
        folder: folder.clone(),
    };
    store.register(&folder, &install).expect("register");
    install
}

#[test]
fn pruning_keeps_the_newest_two_and_those_in_use() {
    let root = scratch("prune");
    let store = EngineStore::new(root.join("engines"));
    for version in ["156.0.1.1", "157.0.1.1", "158.0.1.1", "158.0.2.1"] {
        release(&store, version);
    }
    let in_use: HashSet<EngineVersion> = [EngineVersion("156.0.1.1".into())].into();
    let rollout = Rollout {
        withdrawn: Vec::new(),
        pace: EnginePace::StepByStep,
        now: OffsetDateTime::now_utc(),
    };
    let removed = store.prune(&rollout, &in_use);
    assert_eq!(removed, [EngineVersion("157.0.1.1".into())]);
    let left: Vec<String> = store.installs().into_iter().map(|i| i.version.0).collect();
    assert_eq!(left, ["158.0.2.1", "158.0.1.1", "156.0.1.1"]);
    let latest = store.resolve(&EngineChoice::default()).expect("latest");
    assert_eq!(latest.version.0, "158.0.2.1");
}

#[test]
fn withdrawn_releases_are_kept_and_told_once() {
    let root = scratch("withdrawn");
    let store = EngineStore::new(root.join("engines"));
    assert_eq!(store.keep_withdrawn(&[]), Ok(Vec::new()));
    assert!(!store.root().exists(), "nothing to write");
    for version in ["158.0.1.1", "159.0.1.1"] {
        release(&store, version);
    }
    let taken_back = |version: &str| WithdrawnRelease {
        version: EngineVersion(version.into()),
        build: 1,
        reason: Some("sites can tell it".into()),
    };
    let one = [taken_back("159.0.1.1")];
    assert_eq!(store.keep_withdrawn(&one), Ok(one.to_vec()));
    assert_eq!(store.keep_withdrawn(&one), Ok(Vec::new()), "known already");
    let two = [one[0].clone(), taken_back("157.0.1.1")];
    assert_eq!(store.keep_withdrawn(&two), Ok(vec![two[1].clone()]));
    let later = EngineStore::new(root.join("engines"));
    assert_eq!(later.withdrawn(), two);
    let usable = later.newest_usable().expect("the other release");
    assert_eq!(usable.version.0, "158.0.1.1");
    let latest = later.resolve(&EngineChoice::default()).expect("latest");
    assert_eq!(latest.version.0, "158.0.1.1");
    let named = EngineChoice::Version(EngineVersion("159.0.1.1".into()));
    let named = later.resolve(&named).expect("by its version");
    assert_eq!(named.version.0, "159.0.1.1");
    assert_eq!(store.keep_withdrawn(&[]), Ok(Vec::new()), "a mistake");
    assert_eq!(store.withdrawn(), []);
}
