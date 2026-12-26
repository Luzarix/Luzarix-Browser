//! The extension every Google Chrome has, through the service on the fake engine and without a download (the package is
//! put into the data folder by hand): a profile has it from its first start, and once its user removed it, it stays
//! away.

mod support;

use std::time::Duration;

use lb_extensions::Library;
use lb_server::Server;
use serde_json::{Value, json};
use support::contract::checked;
use support::{Client, client, service, wait_states};

const ID: &str = lb_service::default_extension::ID;

/// The public key of the store's packages of this extension.
const KEY: &str = "MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEAnF7RGLAxIon0/XeNZ4MLdP3DMkoORzEAKVg0sb89JpA/W2osTHr91Wqwdc9l\
    W0mFcSpCYS9Y3e7cUMFo/M2ETASIuZncMiUzX2/0rrWtGQ3UuEj3KSe5PdaVZfisyJw/FebvHwirEWrhqcgzVUj9fL9YjE0G45d1zMKcc1umKvLq\
    PyTznNuKBZ9GJREdGLRJCBmUgCkI8iwtwC+QZTUppmaD50/ksnEUXv+QkgGN07/KoNA5oAgo49Jf1XBoMv4QXtVZQlBYZl84zAsI82hb63a6Gu29\
    U/4qMWDdI7+3Ne5TRvo6Zi3EI4M2NQNplJhik105qrz+eTLJJxvf4slrWwIDAQAB";

fn put_package(service: &lb_service::Service) {
    let folder = service.layout.root().join("docs-offline");
    std::fs::create_dir_all(&folder).expect("folder");
    let manifest = json!({"manifest_version": 3, "name": "Google Docs Offline", "version": "1.2.3", "key": KEY});
    std::fs::write(folder.join("manifest.json"), manifest.to_string()).expect("manifest");
    let library = Library::in_folder(service.layout.default_extension());
    library.add(&folder).expect("a package");
}

/// Starts and stops the profile; what `extensions.list` says while it runs.
async fn run_once(server: &Server, calls: &mut Client) -> Value {
    let mut events = client(server, &["profile.state"]).await;
    let profile = json!({"profile": "Shop"});
    checked(calls, 2, "profiles.start", profile.clone(), None).await;
    wait_states(&mut events, "running", 1, Duration::from_secs(60)).await;
    let list = checked(calls, 3, "extensions.list", profile.clone(), None).await;
    checked(calls, 4, "profiles.stop", profile, None).await;
    list["result"]["extensions"].clone()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_profile_has_it_from_its_first_start_until_its_user_removes_it() {
    let (service, server) = service("default-extension");
    put_package(&service);
    let mut calls = client(&server, &[]).await;
    let create = json!({"meta": {"name": "Shop"}});
    checked(&mut calls, 1, "profiles.create", create, None).await;
    let list = run_once(&server, &mut calls).await;
    let one = &list[0];
    assert_eq!(
        (&one["id"], &one["enabled"], &one["in_every_chrome"]),
        (&json!(ID), &json!(true), &json!(true)),
        "{list}"
    );
    assert_eq!(one["pinned"], false, "Chrome keeps its button in the menu");

    let gone = json!({"profile": "Shop", "extension": ID});
    checked(&mut calls, 5, "extensions.remove", gone, None).await;
    assert_eq!(run_once(&server, &mut calls).await, json!([]));
}
