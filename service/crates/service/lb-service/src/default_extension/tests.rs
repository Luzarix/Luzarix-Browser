//! The service's copy of the package, and imports with and without the recipient's word.

use lb_extensions::pending::Pending;
use serde_json::{Value, json};

use super::*;

/// The public key of the store's packages of this extension (its id is the hash of it).
const KEY: &str = "MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEAnF7RGLAxIon0/XeNZ4MLdP3DMkoORzEAKVg0sb89JpA/W2osTHr91Wqwdc9l\
    W0mFcSpCYS9Y3e7cUMFo/M2ETASIuZncMiUzX2/0rrWtGQ3UuEj3KSe5PdaVZfisyJw/FebvHwirEWrhqcgzVUj9fL9YjE0G45d1zMKcc1umKvLq\
    PyTznNuKBZ9GJREdGLRJCBmUgCkI8iwtwC+QZTUppmaD50/ksnEUXv+QkgGN07/KoNA5oAgo49Jf1XBoMv4QXtVZQlBYZl84zAsI82hb63a6Gu29\
    U/4qMWDdI7+3Ne5TRvo6Zi3EI4M2NQNplJhik105qrz+eTLJJxvf4slrWwIDAQAB";

const OTHER: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

/// A folder that goes with the test.
struct Scratch(PathBuf);

impl Scratch {
    fn named(name: &str) -> Scratch {
        let root = std::env::temp_dir().join(format!("lb-default-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("scratch");
        Scratch(root)
    }

    /// A package with the extension's id.
    fn package(&self) -> Package {
        let folder = self.0.join("files");
        std::fs::create_dir_all(&folder).expect("folder");
        let manifest = json!({"manifest_version": 3, "name": NAME, "version": "1.2.3", "key": KEY});
        std::fs::write(folder.join("manifest.json"), manifest.to_string()).expect("manifest");
        let library = Library::in_folder(self.0.join("library"));
        library.add(&folder).expect("a package")
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn profile_with(extensions: &[&str]) -> Profile {
    let file = include_str!(
        "../../../../../tests/fixtures/engine_models/windows_desktop_proxy_country.json"
    );
    let file: Value = serde_json::from_str(file).expect("JSON");
    let mut profile: Profile = serde_json::from_value(file["profile"].clone()).expect("a profile");
    profile.start.extensions = extensions
        .iter()
        .map(|id| ExtensionId((*id).into()))
        .collect();
    profile
}

fn on(profile: &Profile) -> Vec<&str> {
    let ids = profile.start.extensions.iter();
    ids.map(|id| id.0.as_str()).collect()
}

#[test]
fn an_unconfirmed_import_gets_the_services_copy() {
    let scratch = Scratch::named("unconfirmed");
    let package = scratch.package();
    let user_data = scratch.0.join("user-data");
    let mut profile = profile_with(&[OTHER, ID]);
    keep_in_import(&mut profile, &user_data, false, Some(&package));
    assert_eq!(on(&profile), [ID], "only this one stays on");
    let changes = Pending::of(&user_data).changes().expect("changes");
    assert_eq!(
        changes.remove,
        [ExtensionId(ID.into())],
        "the sender's copy goes"
    );
    assert_eq!(changes.install.len(), 1);
    assert_eq!(changes.install[0].id.0, ID);
}

#[test]
fn a_confirmed_import_keeps_what_the_file_brought() {
    let scratch = Scratch::named("confirmed");
    let package = scratch.package();
    let user_data = scratch.0.join("user-data");
    let mut profile = profile_with(&[OTHER, ID]);
    keep_in_import(&mut profile, &user_data, true, Some(&package));
    assert_eq!(on(&profile), [OTHER, ID]);
    let waits = Pending::of(&user_data).changes().map(|c| c.install.len());
    assert_eq!(waits, Some(1), "the file came without it");
    let before = Pending::of(&user_data).changes();
    keep_in_import(&mut profile, &user_data, true, None);
    assert_eq!(on(&profile), [OTHER, ID], "it is there now");
    assert_eq!(Pending::of(&user_data).changes(), before);
}

#[test]
fn it_stays_away_where_its_user_removed_it_or_there_is_no_package() {
    let scratch = Scratch::named("away");
    let package = scratch.package();
    let user_data = scratch.0.join("user-data");
    let mut without = profile_with(&[OTHER]);
    keep_in_import(&mut without, &user_data, false, Some(&package));
    assert!(on(&without).is_empty());
    let mut offline = profile_with(&[ID]);
    keep_in_import(&mut offline, &user_data, false, None);
    assert!(
        on(&offline).is_empty(),
        "nobody confirmed the sender's copy"
    );
    assert!(Pending::of(&user_data).changes().is_none());
}

#[test]
fn a_package_the_store_did_not_sign_is_not_kept() {
    let scratch = Scratch::named("unsigned");
    let library = Library::in_folder(scratch.0.join("own"));
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let manifest = json!({"manifest_version": 3, "name": NAME, "version": "9", "key": KEY});
    let options = zip::write::SimpleFileOptions::default();
    zip.start_file("manifest.json", options).expect("entry");
    std::io::Write::write_all(&mut zip, manifest.to_string().as_bytes()).expect("written");
    let bytes = zip.finish().expect("a zip").into_inner();
    assert!(take_in(&library, &scratch.0.join("own"), &bytes).is_err());
    assert!(library.list().is_empty());
}

/// Google's server: `cargo test -p lb-service default_extension -- --ignored`.
#[tokio::test]
#[ignore = "downloads the package from Google"]
async fn google_serves_the_package() {
    let scratch = Scratch::named("google");
    let own = DefaultExtension::new(scratch.0.join("own"));
    let requester = Requester {
        chrome_version: "159.0.8154.113".into(),
        os_build: Some("26200".into()),
    };
    let version = fetch(&own, &requester, None).await.expect("a package");
    let package = own.package().expect("kept");
    assert!(package.from_store);
    assert_eq!(version.as_deref(), Some(package.version.as_str()));
    let again = fetch(&own, &requester, version.as_deref()).await;
    assert_eq!(again, Ok(None), "nothing later");
}
