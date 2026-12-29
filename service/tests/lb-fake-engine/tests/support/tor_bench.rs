//! A service whose Tor network is in memory. Whoever uses it never sets `LB_GEO_OFFLINE`.

use std::sync::Arc;
use std::time::Duration;

use lb_api::common::delivery::FilePath;
use lb_server::{EventHub, Server};
use lb_service::Service;
use lb_store::StoreLayout;
use lb_test_proxies::tor::{Exit, FakeTor, Gate, IP_SERVICE};
use lb_upstream::FixedNames;
use serde_json::{Value, json};

use super::{Client, client, wait_states};

/// How long a state is waited for.
pub const LIMIT: Duration = Duration::from_secs(30);

/// Berlin, twice, and Los Angeles, as the GeoIP database of the tests says.
const EXITS: [Exit; 3] = [
    Exit {
        country: "DE",
        address: "192.0.2.10",
    },
    Exit {
        country: "US",
        address: "198.51.100.5",
    },
    Exit {
        country: "DE",
        address: "192.0.2.77",
    },
];

/// The service, a client that asks and one that listens to states and warnings.
pub struct Bench {
    pub network: Arc<FakeTor>,
    pub service: Arc<Service>,
    pub calls: Client,
    pub events: Client,
    pub request: u64,
}

/// A service on a fresh data folder; `gate` says whether Tor lets it in.
pub async fn bench(name: &str, gate: Gate) -> Bench {
    // SAFETY of the test process: every test sets the same value before any host starts.
    unsafe {
        let engine = env!("CARGO_BIN_EXE_lb-fake-engine");
        std::env::set_var(lb_engine_store::EXECUTABLE_OVERRIDE, engine);
    };
    let root = std::env::temp_dir().join(format!("lb-tor-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let hub = Arc::new(EventHub::default());
    let network = FakeTor::with(&EXITS, Arc::new(FixedNames::of([])), gate);
    let opened = Service::open_with(StoreLayout::new(root), hub.clone(), network.clone());
    let (service, _) = opened.expect("open");
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../crates/io/lb-geo/tests/fixtures/city-test.mmdb");
    let mut settings = service.settings();
    settings.geoip_database = Some(FilePath(fixture.to_string_lossy().into_owned()));
    settings.ip_check_services = vec![format!("http://{IP_SERVICE}/")];
    service.set_settings(settings).expect("settings");
    let server = Server::new("lbd/0.1.0", service.methods(), hub);
    let heard = ["profile.state", "profile.warning"];
    Bench {
        network,
        service,
        calls: client(&server, &[]).await,
        events: client(&server, &heard).await,
        request: 0,
    }
}

impl Bench {
    /// Asks and gives the whole answer.
    pub async fn ask(&mut self, method: &str, params: Value) -> Value {
        self.request += 1;
        self.calls.call(self.request, method, params).await
    }

    /// Asks and gives the result.
    pub async fn call(&mut self, method: &str, params: Value) -> Value {
        let answer = self.ask(method, params).await;
        assert!(answer.get("error").is_none(), "{method}: {answer}");
        answer["result"].clone()
    }

    /// A profile with these network settings.
    pub async fn create(&mut self, name: &str, network: Value) {
        let params = json!({"meta": {"name": name}, "network": network});
        self.call("profiles.create", params).await;
    }

    /// Starts a profile.
    pub async fn start(&mut self, name: &str) -> Value {
        self.call("profiles.start", json!({"profile": name})).await
    }

    /// Stops a profile and waits until it has.
    pub async fn stop(&mut self, name: &str) {
        self.call("profiles.stop", json!({"profile": name})).await;
        wait_states(&mut self.events, "stopped", 1, LIMIT).await;
    }

    /// The kind of the refusal of `profiles.change_exit`.
    pub async fn exit_refused(&mut self, name: &str) -> String {
        let answer = self.ask("profiles.change_exit", json!({"profile": name}));
        let answer = answer.await;
        let kind = answer["error"]["data"]["kind"].as_str();
        kind.unwrap_or_else(|| panic!("not refused: {answer}"))
            .to_string()
    }

    /// The clock the profile was given.
    pub fn zone(&self, name: &str) -> String {
        let id = self.service.profiles.resolve(name).expect("id");
        let (_, state) = self.service.profiles.get(&id).expect("state");
        state.resolved.timezone.expect("a clock").0
    }
}
