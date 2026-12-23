//! `cdp.*`: a DevTools browser that answers `Browser.getVersion`, tells the length of every other command, sends a
//! long answer to `Fake.long` and hangs up at `Fake.hangUp`.

use lb_control::cdp::{CdpConnectionParams, CdpSendParams};
use lb_rpc::Empty;
use serde_json::{Value, json};

use super::{parse, value};
use crate::dispatch::{Outcome, not_found, unsupported};
use crate::state::Engine;

pub(crate) fn call(engine: &mut Engine, method: &str, params: Value) -> Outcome {
    match method {
        "cdp.open" => Outcome::plain(parse::<CdpConnectionParams>(params).map(|p| {
            engine.cdp.insert(p.connection.0, String::new());
            value(Empty {})
        })),
        "cdp.send" => match parse::<CdpSendParams>(params) {
            Ok(params) => send(engine, params),
            Err(problem) => Outcome::plain(Err(problem)),
        },
        "cdp.close" => Outcome::plain(parse::<CdpConnectionParams>(params).and_then(|p| {
            engine
                .cdp
                .remove(&p.connection.0)
                .map(|_| value(Empty {}))
                .ok_or_else(|| not_found("connection"))
        })),
        _ => unsupported(method),
    }
}

fn send(engine: &mut Engine, params: CdpSendParams) -> Outcome {
    let connection = params.connection.0;
    let Some(incoming) = engine.cdp.get_mut(&connection) else {
        return Outcome::plain(Err(not_found("connection")));
    };
    incoming.push_str(&params.message);
    let mut events = Vec::new();
    if !params.more {
        let text = std::mem::take(incoming);
        events.push(answer(&connection, &text));
    }
    Outcome {
        result: Ok(value(Empty {})),
        events,
    }
}

/// The event a complete command brings.
fn answer(connection: &str, text: &str) -> (String, Value) {
    let command: Value = serde_json::from_str(text).unwrap_or_default();
    let result = match command["method"].as_str() {
        Some("Fake.hangUp") => {
            return ("cdp.closed".into(), json!({"connection": connection}));
        }
        Some("Browser.getVersion") => {
            json!({"protocolVersion": "1.3", "product": format!("Chrome/{}", crate::FAKE_VERSION)})
        }
        Some("Fake.long") => json!({"data": "x".repeat(3_000_000)}),
        _ => json!({"length": text.len()}),
    };
    let message = json!({"id": command["id"], "result": result}).to_string();
    (
        "cdp.message".into(),
        json!({"connection": connection, "message": message}),
    )
}
