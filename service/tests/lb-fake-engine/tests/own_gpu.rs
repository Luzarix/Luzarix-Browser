//! The computer's own graphics card (ADR 0017): the service reads it with an engine nobody sees, profiles have it, and
//! its record goes with a profile to another computer.

mod support;

use lb_platform::host::{HostFacts, HostGpu};
use serde_json::{Value, json};
use support::contract::checked;
use support::{Client, client, service};

const CARD: &str = "AMD Radeon(TM) R3 Graphics";

fn laptop() -> HostFacts {
    HostFacts {
        gpus: vec![HostGpu::new(CARD, Some(496))],
        portable: true,
        ..Default::default()
    }
}

/// The findings about the card of a profile's model.
async fn findings(calls: &mut Client, profile: &Value) -> Vec<String> {
    let validate = json!({"device": profile["device"]});
    let report = checked(calls, 8, "fingerprint.validate", validate, None).await;
    let all = report["result"]["findings"].as_array().cloned();
    let rules = all.into_iter().flatten().map(|f| f["rule"].to_string());
    // The computers that run the checks have no card.
    rules
        .filter(|rule| rule.contains("gpu") || rule.contains("references"))
        .filter(|rule| !rule.contains("drawn_by_a_card"))
        .collect()
}

async fn offered(calls: &mut Client) -> bool {
    let list = checked(
        calls,
        9,
        "fingerprint.catalog.list",
        json!({"kind": "gpu"}),
        None,
    )
    .await;
    let sets = list["result"]["sets"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    sets.iter()
        .any(|set| set["title"].as_str().is_some_and(|t| t.contains(CARD)))
}

#[tokio::test(flavor = "multi_thread")]
async fn a_card_nobody_recorded_is_read_once_and_goes_with_its_profile() {
    let (here, server) = service("own-gpu-here");
    let (_there, other) = service("own-gpu-there");
    let mut calls = client(&server, &[]).await;
    assert!(!offered(&mut calls).await);
    let read = lb_service::own_gpu::read_card(&here, &laptop()).await;
    let set = read.expect("the card is read").expect("a set");
    assert!(
        set.starts_with("this-computer/amd-radeon-tm-r3-graphics-"),
        "{set}"
    );
    let again = lb_service::own_gpu::read_card(&here, &laptop()).await;
    assert_eq!(again, Ok(None), "once");
    let left = std::fs::read_dir(here.layout.catalog()).expect("the catalogue's folder");
    let names = left.filter_map(|entry| entry.ok()?.file_name().into_string().ok());
    let scratch: Vec<String> = names.filter(|name| name.starts_with('.')).collect();
    assert_eq!(scratch, Vec::<String>::new());
    assert!(offered(&mut calls).await);

    let create = json!({"meta": {"name": "Shop"}, "device": {"generate": {}}});
    let made = checked(&mut calls, 1, "profiles.create", create, None).await;
    let profile = &made["result"]["profile"];
    assert_eq!(profile["device"]["gpu"]["set"], json!(set), "{made}");
    assert_eq!(findings(&mut calls, profile).await, Vec::<String>::new());

    let file = here
        .layout
        .root()
        .join("shop.lbprofile")
        .to_string_lossy()
        .into_owned();
    let secret = json!({"password": "a long password"});
    let export = json!({"profiles": ["Shop"], "to": file, "mode": "copy", "protect": secret});
    checked(&mut calls, 2, "profiles.export", export, None).await;
    let mut there = client(&other, &[]).await;
    let import = json!({"path": file, "password": "a long password", "on_conflict": "copy"});
    checked(&mut there, 3, "profiles.import", import, None).await;
    let known = findings(&mut there, profile).await;
    let unknown = known.iter().any(|rule| rule.contains("references"));
    assert!(!unknown, "the record came along: {known:?}");
    assert!(!offered(&mut there).await, "for this profile only");
}
