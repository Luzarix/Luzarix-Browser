//! `frames.*`, `script.evaluate`, `automation.*`, `network.*`; `stream.*` is not modelled.

use lb_api::methods::frames::open::{FramesHandle, FramesId, FramesOpenParams};
use serde_json::{Value, json};

use super::{parse, value};
use crate::dispatch::{Outcome, not_found, unsupported};
use crate::state::Engine;

pub(crate) fn call(engine: &mut Engine, method: &str, params: Value) -> Outcome {
    let profile = params["profile"].as_str().unwrap_or_default().to_string();
    let Some(context) = engine.context(&profile) else {
        return Outcome::plain(Err(not_found("context")));
    };
    let result = match method {
        "frames.open" => parse::<FramesOpenParams>(params).map(|p| {
            let id = format!("fr-{}", context.frames.len() + 1);
            context.frames.push(id.clone());
            value(FramesHandle {
                frames: FramesId(id.clone()),
                kind: p.kind,
                name: format!("Local\\luzarix-browser-fake-{id}"),
                size_bytes: Some(4096),
                layout: Some("lfr/1".into()),
                width: 1600,
                height: 900,
            })
        }),
        "frames.close" => {
            let id = params["frames"].as_str().unwrap_or_default().to_string();
            context.frames.retain(|f| *f != id);
            Ok(json!({}))
        }
        "script.evaluate" => {
            let inputs = params["expression"] == "fake:inputs";
            let result = if inputs {
                Value::Array(context.inputs.clone())
            } else {
                Value::Null
            };
            Ok(json!({"value": result, "type": if inputs { "object" } else { "undefined" }}))
        }
        "automation.cdp.enable" => Ok(json!({"ws_url": "ws://127.0.0.1:9/devtools/browser/fake"})),
        "automation.cdp.disable" | "network.log.subscribe" => Ok(json!({})),
        "network.rules.set" => Ok(json!({"count": params["rules"].as_array().map_or(0, Vec::len)})),
        _ => return unsupported(method),
    };
    Outcome::plain(result)
}
