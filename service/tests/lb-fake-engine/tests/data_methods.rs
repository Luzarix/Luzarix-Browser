//! `cookies` and `storage` through the service on the fake engine: cookie text (Netscape, JSON) goes in with
//! `cookies.import` and comes out with `cookies.export`, inline or to a file; `get`, `delete` and `storage.clear`
//! pass on to the engine; every answer is valid against `docs/reference/api.schema.json`.

mod support;

use std::time::Duration;

use serde_json::{Value, json};
use support::contract::checked;
use support::{Client, client, service, wait_states};

const NETSCAPE: &str = "# Netscape HTTP Cookie File\n\
                        .shop.example\tTRUE\t/\tTRUE\t1900000000\tsid\tabc\n\
                        #HttpOnly_shop.example\tFALSE\t/\tFALSE\t0\ttoken\tt1\n\
                        broken line\n";

async fn running(server: &lb_server::Server, name: &str) -> Client {
    let mut events = client(server, &["profile.state"]).await;
    let mut calls = client(server, &[]).await;
    calls
        .call(1, "profiles.create", json!({"meta": {"name": name}}))
        .await;
    calls
        .call(2, "profiles.start", json!({"profile": name}))
        .await;
    wait_states(&mut events, "running", 1, Duration::from_secs(60)).await;
    calls
}

fn names(cookies: &Value) -> Vec<&str> {
    let mut names: Vec<&str> = cookies
        .as_array()
        .expect("cookies")
        .iter()
        .filter_map(|c| c["name"].as_str())
        .collect();
    names.sort_unstable();
    names
}

/// A running profile with the two cookies of `NETSCAPE`.
async fn with_cookies(server: &lb_server::Server, name: &str) -> Client {
    let mut calls = running(server, name).await;
    let import = json!({"profile": name, "format": "netscape", "text": NETSCAPE});
    let imported = checked(&mut calls, 3, "cookies.import", import, None).await;
    assert_eq!(
        imported["result"]["count"], 2,
        "the broken line is left out"
    );
    calls
}

#[tokio::test(flavor = "multi_thread")]
async fn cookies_come_out_as_json_or_into_a_netscape_file() {
    let (_service, server) = service("cookie-export");
    let mut calls = with_cookies(&server, "Jar").await;
    let listed = checked(
        &mut calls,
        4,
        "cookies.get",
        json!({"profile": "Jar"}),
        None,
    )
    .await;
    assert_eq!(names(&listed["result"]["cookies"]), ["sid", "token"]);

    let inline = json!({"profile": "Jar"});
    let inline = checked(&mut calls, 5, "cookies.export", inline, None).await;
    let text = inline["result"]["data"].as_str().expect("inline text");
    let exported: Value = serde_json::from_str(text).expect("JSON");
    assert_eq!(names(&exported), ["sid", "token"]);
    let token = exported
        .as_array()
        .and_then(|all| all.iter().find(|c| c["name"] == "token"))
        .expect("token");
    assert_eq!(
        (token["domain"].as_str(), token["http_only"].as_bool()),
        (Some("shop.example"), Some(true))
    );

    let folder = std::env::temp_dir().join(format!("lb-cookie-export-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("folder");
    let file = folder.join("cookies.txt");
    let file = file.to_string_lossy().replace('\\', "/");
    let to_file = json!({"profile": "Jar", "format": "netscape", "to": {"file": file}});
    let written = checked(&mut calls, 6, "cookies.export", to_file, None).await;
    assert_eq!(written["result"]["path"], file.as_str());
    let saved = std::fs::read_to_string(&file).expect("the file");
    let _ = std::fs::remove_dir_all(&folder);
    assert!(
        saved.contains("#HttpOnly_shop.example\tFALSE\t/\tFALSE\t0\ttoken\tt1"),
        "{saved}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn cookies_are_deleted_storage_is_cleared_and_text_without_cookies_is_refused() {
    let (_service, server) = service("cookie-delete");
    let mut calls = with_cookies(&server, "Jar").await;
    let sid = json!({"profile": "Jar", "name": "sid"});
    let deleted = checked(&mut calls, 4, "cookies.delete", sid, None).await;
    assert_eq!(deleted["result"]["count"], 1);
    let clear = json!({"profile": "Jar", "types": ["cookies", "local_storage"]});
    checked(&mut calls, 5, "storage.clear", clear, None).await;
    let left = checked(
        &mut calls,
        8,
        "cookies.get",
        json!({"profile": "Jar"}),
        None,
    )
    .await;
    assert_eq!(names(&left["result"]["cookies"]), Vec::<&str>::new());

    let refused = Some("invalid_params");
    let bad = json!({"profile": "Jar", "text": "{not json"});
    checked(&mut calls, 6, "cookies.import", bad, refused).await;
    let none = json!({"profile": "Jar", "format": "netscape", "text": "# only a comment\n"});
    checked(&mut calls, 7, "cookies.import", none, refused).await;
}
