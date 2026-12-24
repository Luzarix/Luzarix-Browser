//! Lossless transfer rules on fake-engine hosts: the continuity digest survives a round trip, a changed exit
//! country is exactly one documented difference, repeated imports update or copy, a copy keeps the sender working,
//! and a working profile has no file outside the file map.

mod support;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use lb_profile_schema::ProfileId;
use lb_profile_schema::locale::CountryCode;
use lb_profile_schema::resolved::Exit;
use lb_server::Server;
use lb_service::Service;
use serde_json::{Value, json};
use support::{Client, client, service, wait_states};

struct Side {
    service: Arc<Service>,
    events: Client,
    calls: Client,
}

async fn side(name: &str) -> (Side, Server) {
    let (service, server) = service(name);
    let events = client(&server, &["profile.state", "profile.warning"]).await;
    let calls = client(&server, &[]).await;
    (
        Side {
            service,
            events,
            calls,
        },
        server,
    )
}

async fn ok(calls: &mut Client, id: u64, method: &str, params: Value) -> Value {
    calls
        .send(json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}))
        .await;
    let answer = calls.receive_within(Duration::from_secs(60)).await;
    assert!(answer.get("result").is_some(), "{method}: {answer}");
    answer["result"].clone()
}

impl Side {
    async fn run_once(&mut self, name: &str) -> Vec<Value> {
        ok(
            &mut self.calls,
            100,
            "profiles.start",
            json!({"profile": name}),
        )
        .await;
        let seen = wait_states(&mut self.events, "running", 1, Duration::from_secs(30)).await;
        ok(
            &mut self.calls,
            101,
            "profiles.stop",
            json!({"profile": name}),
        )
        .await;
        seen
    }

    fn id(&self, name: &str) -> ProfileId {
        self.service.profiles.resolve(name).expect("profile")
    }

    fn set_country(&self, name: &str, country: &str) {
        let (_, mut state) = self.service.profiles.get(&self.id(name)).expect("state");
        state.resolved.exit = Some(Exit {
            ips: Vec::new(),
            country: CountryCode(country.into()),
            city: None,
            udp: true,
        });
        self.service
            .profiles
            .write_state(&mut state)
            .expect("write");
    }

    /// The stopped profile has its digest and compacted databases.
    fn assert_ready_to_move(&self, name: &str) {
        let (layout, id) = (&self.service.layout, self.id(name));
        assert!(
            layout.profile(&id).join("digest.json").exists(),
            "digest at stop"
        );
        let log = layout
            .user_data(&id)
            .join("Default/Local Storage/leveldb/000003.log");
        let size = std::fs::metadata(log).expect("the run's database").len();
        assert_eq!(size, 1 << 10, "compacted at stop");
    }

    fn outcome(&self, name: &str) -> Value {
        let path = self
            .service
            .layout
            .profile(&self.id(name))
            .join("continuity.json");
        for _ in 0..100 {
            if let Some(value) = std::fs::read(&path)
                .ok()
                .and_then(|b| serde_json::from_slice(&b).ok())
            {
                return value;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        panic!("no continuity result for {name}");
    }
}

async fn transfer(from: &mut Side, to: &mut Side, name: &str, mode: &str) -> PathBuf {
    let code = ok(&mut to.calls, 1, "transfer.identity", json!({})).await["recipient_code"].clone();
    let file = from
        .service
        .layout
        .root()
        .join(format!("{name}-{mode}.lbprofile"));
    let export = json!({"profiles": [name], "to": file.to_string_lossy(), "protect": {"recipients": [code]}, "mode": mode});
    ok(&mut from.calls, 2, "profiles.export", export).await;
    file
}

async fn import(to: &mut Side, file: &std::path::Path, on_conflict: &str) -> Value {
    let params = json!({"path": file.to_string_lossy(), "on_conflict": on_conflict});
    ok(&mut to.calls, 3, "profiles.import", params).await
}

#[tokio::test(flavor = "multi_thread")]
async fn the_digest_survives_and_another_country_is_one_difference() {
    let (mut sender, _a) = side("continuity-sender").await;
    let (mut recipient, _b) = side("continuity-recipient").await;
    for name in ["Same", "Moved"] {
        ok(
            &mut sender.calls,
            10,
            "profiles.create",
            json!({"meta": {"name": name}}),
        )
        .await;
        sender.set_country(name, "DE");
        sender.run_once(name).await;
        sender.assert_ready_to_move(name);
        let file = transfer(&mut sender, &mut recipient, name, "move").await;
        import(&mut recipient, &file, "update").await;
    }
    let seen = recipient.run_once("Same").await;
    let same = recipient.outcome("Same");
    assert_eq!(same["complete"], true, "{same}");
    assert!(
        !seen.iter().any(|m| m["method"] == "profile.warning"),
        "{seen:?}"
    );
    recipient.set_country("Moved", "FR");
    recipient.run_once("Moved").await;
    let moved = recipient.outcome("Moved");
    assert_eq!(
        moved["differences"].as_array().map(Vec::len),
        Some(1),
        "{moved}"
    );
    assert_eq!(
        moved["differences"][0][0],
        "transfer.difference.exit_country"
    );
    assert_eq!(
        moved["differences"][0][1],
        json!({"before": "DE", "after": "FR"})
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn repeated_imports_update_or_copy_and_a_copy_keeps_the_sender() {
    let (mut sender, _a) = side("conflict-sender").await;
    let (mut recipient, _b) = side("conflict-recipient").await;
    ok(
        &mut sender.calls,
        10,
        "profiles.create",
        json!({"meta": {"name": "Shop"}}),
    )
    .await;
    let file = transfer(&mut sender, &mut recipient, "Shop", "copy").await;
    sender.run_once("Shop").await;
    assert_eq!(
        import(&mut recipient, &file, "update").await["profiles"]
            .as_array()
            .map(Vec::len),
        Some(1)
    );
    let again = import(&mut recipient, &file, "update").await;
    assert_eq!(
        again["profiles"],
        json!([]),
        "not newer: the profile here stays"
    );
    let copied = import(&mut recipient, &file, "copy").await;
    assert_eq!(copied["profiles"][0]["name"], "Shop (2)");
    assert_ne!(copied["profiles"][0]["id"], json!(sender.id("Shop").0));
    let map = lb_transfer::file_map::builtin();
    let user_data = sender.service.layout.user_data(&sender.id("Shop"));
    assert!(
        lb_transfer::file_map::unmapped(&map, &user_data).is_empty(),
        "a working profile stays inside the map"
    );
}
