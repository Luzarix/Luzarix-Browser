//! The fake engine passes the `lbc/1` contract: driven by the recorded service requests of
//! `docs/reference/examples/control-*.json`, everything it sends validates against
//! `docs/reference/control.schema.json`.

use std::path::PathBuf;
use std::time::Duration;

use jsonschema::Validator;
use lb_fake_engine::faults::Faults;
use serde_json::{Value, json};
use tokio::io::{
    AsyncBufReadExt, AsyncWriteExt, BufReader, DuplexStream, Lines, ReadHalf, WriteHalf,
};

fn docs() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../docs/reference")
}

fn validator(root: &Value, schema: &Value) -> Validator {
    let mut document = json!({ "$schema": root["$schema"], "$defs": root["$defs"] });
    document
        .as_object_mut()
        .expect("object")
        .extend(schema.as_object().expect("schema").clone());
    jsonschema::validator_for(&document).expect("compiles")
}

struct Service {
    lines: Lines<BufReader<ReadHalf<DuplexStream>>>,
    writer: WriteHalf<DuplexStream>,
    root: Value,
}

impl Service {
    async fn next(&mut self) -> Value {
        let line = tokio::time::timeout(Duration::from_secs(5), self.lines.next_line())
            .await
            .expect("in time")
            .expect("read")
            .expect("a line");
        serde_json::from_str(&line).expect("json")
    }

    async fn send(&mut self, message: &Value) {
        let mut line = serde_json::to_vec(message).expect("json");
        line.push(b'\n');
        self.writer.write_all(&line).await.expect("send");
    }

    fn check(&self, table: &str, name: &str, member: &str, instance: &Value) {
        let schema = &self.root[table][name][member];
        let errors: Vec<String> = validator(&self.root, schema)
            .iter_errors(instance)
            .map(|e| e.to_string())
            .collect();
        assert!(errors.is_empty(), "{name} {member}: {errors:?}\n{instance}");
    }

    /// Sends a request and checks every event before the answer and the answer itself.
    async fn call(&mut self, request: &Value) -> Value {
        self.send(request).await;
        loop {
            let message = self.next().await;
            if let Some(method) = message.get("method").and_then(Value::as_str) {
                self.check("x-lbc-events", method, "params", &message["params"]);
                continue;
            }
            assert_eq!(message["id"], request["id"]);
            let result = message
                .get("result")
                .unwrap_or_else(|| panic!("{} failed: {message}", request["method"]));
            self.check(
                "x-lbc-methods",
                request["method"].as_str().expect("method"),
                "result",
                result,
            );
            return message;
        }
    }
}

async fn connected() -> Service {
    let (service_end, engine_end) = tokio::io::duplex(1 << 20);
    tokio::spawn(async move { lb_fake_engine::run(engine_end, "one-time-token").await });
    let (reader, writer) = tokio::io::split(service_end);
    let root = lb_control::control_schema();
    let mut service = Service {
        lines: BufReader::new(reader).lines(),
        writer,
        root,
    };
    let hello = service.next().await;
    assert_eq!(hello["method"], "host.hello");
    service.check(
        "x-lbc-engine-methods",
        "host.hello",
        "params",
        &hello["params"],
    );
    assert_eq!(hello["params"]["token"], "one-time-token");
    service
        .send(&json!({"jsonrpc": "2.0", "id": hello["id"], "result": {"version": "1.0"}}))
        .await;
    assert_eq!(service.next().await["method"], "host.ready");
    service
}

#[tokio::test]
async fn recorded_service_requests_get_valid_answers() {
    let mut service = connected().await;
    for name in [
        "control-host-start.json",
        "control-page-and-frames.json",
        "control-digest.json",
    ] {
        let items: Vec<Value> = serde_json::from_str(
            &std::fs::read_to_string(docs().join("examples").join(name)).expect("read"),
        )
        .expect("json");
        for item in items
            .iter()
            .filter(|i| i["from"] == "service" && i["message"].get("method").is_some())
        {
            service.call(&item["message"]).await;
        }
    }
}

#[tokio::test]
async fn pages_load_recorded_models_and_input_is_echoed() {
    let mut service = connected().await;
    let profile = "ef5c6bef-9be9-4a36-9a1d-515c8856ac5e";
    let open = json!({"jsonrpc": "2.0", "id": 1, "method": "contexts.open", "params": serde_json::from_str::<Vec<Value>>(
        &std::fs::read_to_string(docs().join("examples/control-host-start.json")).expect("read")).expect("json")[3]["message"]["params"]});
    service.call(&open).await;
    let navigate = json!({"jsonrpc": "2.0", "id": 2, "method": "pages.navigate",
        "params": {"profile": profile, "url": "https://example.com/login"}});
    assert_eq!(
        service.call(&navigate).await["result"]["page"]["title"],
        "Sign in — Example"
    );
    let snapshot = json!({"jsonrpc": "2.0", "id": 3, "method": "tracer.snapshot", "params": {"profile": profile}});
    let nodes = service.call(&snapshot).await["result"]["model"]["nodes"].clone();
    let sign_in = nodes
        .as_array()
        .and_then(|nodes| nodes.iter().find(|node| node["ref"] == "f0:n10"))
        .expect("the button");
    assert_eq!(sign_in["name"], "Sign in");
    let locate = json!({"jsonrpc": "2.0", "id": 6, "method": "element.locate", "params": {"profile": profile, "element": {"ref": "f0:n10"}}});
    let press = service.call(&locate).await["result"]["press"].clone();
    assert_eq!(
        (press["x"].as_f64(), press["y"].as_f64()),
        (Some(800.0), Some(462.0))
    );
    let click = json!({"jsonrpc": "2.0", "id": 4, "method": "input.mouse", "params": {"profile": profile, "event": {"action": "click", "x": 800.0, "y": 462.0}}});
    service.call(&click).await;
    let inputs = json!({"jsonrpc": "2.0", "id": 5, "method": "script.evaluate", "params": {"profile": profile, "expression": "fake:inputs"}});
    let echoed = service.call(&inputs).await;
    assert_eq!(echoed["result"]["value"][0]["method"], "input.mouse");
}

#[test]
fn faults_parse() {
    let faults = Faults::parse("slow-start:1500, crash-after:20000,unknown:1,disconnect-after:x");
    assert_eq!(faults.slow_start, Some(Duration::from_millis(1500)));
    assert_eq!(faults.crash_after, Some(Duration::from_millis(20000)));
    assert_eq!(faults.disconnect_after, None);
}
