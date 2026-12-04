//! A service on a scratch data folder behind the real server, and in-memory clients.

#![allow(dead_code, unreachable_pub)]

mod client;

use std::sync::Arc;

pub use client::Client;
use lb_server::{EventHub, Server};
use lb_service::Service;
use lb_store::StoreLayout;
use serde_json::{Value, json};

/// A running service and its server.
pub struct Setup {
    pub service: Arc<Service>,
    pub server: Server,
}

/// A service on a fresh data folder named after the test.
pub fn setup(name: &str) -> Setup {
    let root = std::env::temp_dir().join(format!("lb-service-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let events = Arc::new(EventHub::default());
    let (service, problems) = Service::open(StoreLayout::new(root), events.clone()).expect("open");
    assert!(problems.is_empty());
    let server = Server::new("lbd/0.1.0", service.methods(), events);
    Setup { service, server }
}

impl Setup {
    /// A client that said hello as `name/1.0`, listening to `events`.
    pub async fn client(&self, name: &str, events: &[&str]) -> Client {
        let mut client = Client::connect(&self.server, 1 << 20);
        client
            .send(json!({"jsonrpc": "2.0", "id": 0, "method": "session.hello",
            "params": {"client": format!("{name}/1.0"), "versions": ["1.0"], "events": events}}))
            .await;
        let hello = client.receive().await;
        assert_eq!(hello["result"]["version"], "1.0", "{hello}");
        client
    }
}

/// `profiles.create` params of a generated profile named `name`.
pub fn create_params(name: &str) -> Value {
    json!({"meta": {"name": name, "tags": ["test"]}, "device": {"generate": {}}})
}
