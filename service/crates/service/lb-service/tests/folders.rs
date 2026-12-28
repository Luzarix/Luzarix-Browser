//! Folders over the API: made, listed with the ones the profiles name, renamed and removed with all of their profiles,
//! names without case, ownership.

mod support;

use lb_store::StoreLayout;
use serde_json::{Value, json};
use support::{Client, Setup, create_params, setup};

/// Creates a profile in a folder.
async fn create_in(client: &mut Client, name: &str, folder: &str) -> Value {
    let mut params = create_params(name);
    params["meta"]["folder"] = json!(folder);
    client.call(1, "profiles.create", params).await["result"]["profile"].clone()
}

async fn folder_of(client: &mut Client, profile: &str) -> Value {
    let selector = json!({"profile": profile});
    client.call(2, "profiles.get", selector).await["result"]["profile"]["folder"].clone()
}

/// The list as `[name, colour, profiles]`.
async fn listed(client: &mut Client) -> Value {
    let list = client.call(3, "folders.list", json!({})).await;
    let folders = list["result"]["folders"].as_array().expect("folders");
    let row = |folder: &Value| json!([folder["name"], folder["color"], folder["profiles"]]);
    folders.iter().map(row).collect()
}

fn kind(answer: &Value) -> &str {
    answer["error"]["data"]["kind"].as_str().unwrap_or("none")
}

#[tokio::test]
async fn an_empty_folder_exists_under_one_name() {
    let setup = setup("folders-made");
    let mut watching = setup.client("watcher", &["folders.*"]).await;
    let mut client = setup.client("manager", &[]).await;
    let params = json!({"name": "  Shops ", "color": "teal"});
    let made = client.call(1, "folders.create", params).await;
    let shops = json!({"name": "Shops", "color": "teal", "profiles": 0});
    assert_eq!(made["result"], shops);
    let told = watching.receive().await;
    assert_eq!(told["method"], "folders.changed");
    assert_eq!(told["params"]["by"], "manager/1.0");
    let refusals = [
        ("SHOPS", "conflict"),
        ("  ", "invalid_params"),
        ("two\nlines", "invalid_params"),
        (&"x".repeat(129), "invalid_params"),
    ];
    for (name, refusal) in refusals {
        let params = json!({"name": name});
        let refused = client.call(2, "folders.create", params).await;
        assert_eq!(kind(&refused), refusal, "{refused}");
    }
    assert_eq!(listed(&mut client).await, json!([["Shops", "teal", 0]]));
}

#[tokio::test]
async fn a_profile_brings_its_folder_and_the_folder_outlives_it() {
    let setup = setup("folders-named");
    let mut watching = setup.client("watcher", &["folders.*"]).await;
    let mut client = setup.client("manager", &[]).await;
    create_in(&mut client, "A", "Shops").await;
    assert_eq!(watching.receive().await["method"], "folders.changed");
    let spelled = create_in(&mut client, "B", " shops").await;
    assert_eq!(spelled["folder"], "Shops", "one folder has one name");
    let nowhere = create_in(&mut client, "C", " ").await;
    assert!(nowhere.get("folder").is_none(), "{nowhere}");
    assert_eq!(listed(&mut client).await, json!([["Shops", null, 2]]));
    let params = json!({"folder": "SHOPS"});
    let found = client.call(4, "profiles.list", params).await;
    assert_eq!(found["result"]["total"], 2);
    for name in ["A", "B"] {
        let selector = json!({"profile": name});
        client.call(5, "profiles.delete", selector).await;
    }
    assert_eq!(listed(&mut client).await, json!([["Shops", null, 0]]));
}

#[tokio::test]
async fn a_rename_and_a_removal_are_for_every_profile() {
    let setup = setup("folders-changed");
    let mut client = setup.client("manager", &[]).await;
    for (name, folder) in [("A", "Shops"), ("B", "Shops"), ("C", "Banks")] {
        create_in(&mut client, name, folder).await;
    }
    let to_taken = json!({"folder": "shops", "name": "banks"});
    let refused = client.call(1, "folders.rename", to_taken).await;
    assert_eq!(kind(&refused), "conflict", "{refused}");
    let renamed = client
        .call(
            2,
            "folders.rename",
            json!({"folder": "shops", "name": "Stores"}),
        )
        .await;
    assert_eq!(renamed["result"], json!({"name": "Stores", "profiles": 2}));
    assert_eq!(folder_of(&mut client, "A").await, "Stores");
    let coloured = client
        .call(
            3,
            "folders.set_color",
            json!({"folder": "stores", "color": "red"}),
        )
        .await;
    assert_eq!(coloured["result"]["color"], "red");
    let plain = client
        .call(4, "folders.set_color", json!({"folder": "Stores"}))
        .await;
    assert!(plain["result"].get("color").is_none(), "{plain}");
    let removed = client
        .call(5, "folders.delete", json!({"folder": "STORES"}))
        .await;
    assert_eq!(removed["result"], json!({"profiles": 2}));
    assert_eq!(
        folder_of(&mut client, "B").await,
        Value::Null,
        "the profile stays"
    );
    assert_eq!(listed(&mut client).await, json!([["Banks", null, 1]]));
    let gone = client
        .call(6, "folders.delete", json!({"folder": "Stores"}))
        .await;
    assert_eq!(kind(&gone), "not_found");
}

#[tokio::test]
async fn profiles_of_another_client_need_force() {
    let setup = setup("folders-force");
    let mut owner = setup.client("lbctl", &[]).await;
    create_in(&mut owner, "Owned", "Shops").await;
    let mut other = setup.client("manager", &[]).await;
    for (method, mut params) in [
        (
            "folders.rename",
            json!({"folder": "Shops", "name": "Stores"}),
        ),
        ("folders.delete", json!({"folder": "Stores"})),
    ] {
        let refused = other.call(1, method, params.clone()).await;
        if method == "folders.rename" {
            assert_eq!(refused["error"]["data"]["detail"], "lbctl/1.0", "{refused}");
        }
        assert_eq!(kind(&refused), "force_required", "{refused}");
        params["force"] = json!(true);
        let forced = other.call(2, method, params).await;
        assert!(forced.get("result").is_some(), "{forced}");
    }
    assert_eq!(listed(&mut other).await, json!([]));
}

#[tokio::test]
async fn folders_of_profiles_from_before_are_kept() {
    let before = setup("folders-before");
    let mut client = before.client("manager", &[]).await;
    create_in(&mut client, "A", "Old shops").await;
    drop(client);
    let root = before.service.layout.root().to_path_buf();
    drop(before);
    let layout = StoreLayout::new(&root);
    std::fs::remove_file(layout.folders()).expect("as if it never was there");
    let events = std::sync::Arc::new(lb_server::EventHub::default());
    let (service, problems) = lb_service::Service::open(layout, events.clone()).expect("open");
    assert!(problems.is_empty(), "{problems:?}");
    let server = lb_server::Server::new("lbd/0.1.0", service.methods(), events);
    let mut client = Setup { service, server }.client("manager", &[]).await;
    assert_eq!(listed(&mut client).await, json!([["Old shops", null, 1]]));
    let selector = json!({"profile": "A"});
    let gone = client.call(4, "profiles.delete", selector).await;
    assert!(gone.get("result").is_some(), "{gone}");
    let empty = json!([["Old shops", null, 0]]);
    assert_eq!(listed(&mut client).await, empty, "kept since the start");
}
