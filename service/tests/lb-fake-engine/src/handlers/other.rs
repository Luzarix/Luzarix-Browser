//! `frames.*` (rings with test frames), `script.evaluate` (`fake:close_windows` sends `host.windows_closed`),
//! `network.*`.

use lb_api::methods::frames::open::{FramesHandle, FramesId, FramesOpenParams};
use lb_api::{ErrorKind, ErrorObject};
use lb_formats::ring_layout::{HEADER_SIZE, WRITER_SLOTS};
use lb_frames::layout::slot_size;
use serde_json::{Value, json};

use super::{parse, value};
use crate::dispatch::{Outcome, not_found, unsupported};
use crate::frames::FrameSource;
use crate::state::{Context, Engine};

pub(crate) fn call(engine: &mut Engine, method: &str, params: Value) -> Outcome {
    let profile = params["profile"].as_str().unwrap_or_default().to_string();
    let Some(context) = engine.context(&profile) else {
        return Outcome::plain(Err(not_found("context")));
    };
    if method == "script.evaluate" && params["expression"] == "fake:close_windows" {
        // As a user closing the profile's last window in a visible host.
        return Outcome {
            result: Ok(json!({"value": null, "type": "undefined"})),
            events: vec![("host.windows_closed".into(), json!({"profile": profile}))],
        };
    }
    let result = match method {
        "frames.open" => parse::<FramesOpenParams>(params).and_then(|p| {
            context.next_frames += 1;
            let id = format!("fr-{}", context.next_frames);
            let max = p.max_size.as_ref().map(|size| (size.width, size.height));
            let fps = u32::from(p.max_fps.unwrap_or(30));
            let source = FrameSource::start(id.clone(), max, fps)
                .map_err(|e| ErrorObject::new(ErrorKind::Resource, e))?;
            let slots = WRITER_SLOTS as usize * slot_size(source.width * 4, source.height);
            let handle = FramesHandle {
                frames: FramesId(id),
                kind: p.kind,
                name: source.name.clone(),
                size_bytes: Some((HEADER_SIZE + slots) as u64),
                layout: Some("lfr/1".into()),
                width: source.width,
                height: source.height,
            };
            context.frames.push(source);
            Ok(value(handle))
        }),
        "frames.close" => {
            let id = params["frames"].as_str().unwrap_or_default().to_string();
            context.frames.retain(|f| f.id != id);
            Ok(json!({}))
        }
        "script.evaluate" => Ok(evaluate(context, &params)),
        "network.log.subscribe" => {
            context.network_log = params["enabled"].as_bool().unwrap_or(false);
            Ok(json!({}))
        }
        "network.rules.set" => Ok(json!({"count": params["rules"].as_array().map_or(0, Vec::len)})),
        _ => return unsupported(method),
    };
    Outcome::plain(result)
}

/// `script.evaluate`: the input echo for `fake:inputs`, the parity signals for the parity collector, else nothing.
fn evaluate(context: &Context, params: &Value) -> Value {
    let expression = params["expression"].as_str().unwrap_or_default();
    let result = if expression == "fake:inputs" {
        Value::Array(context.inputs.clone())
    } else if expression.contains(crate::parity::COLLECTOR_MARK) {
        crate::parity::signals()
    } else if expression.contains(crate::card::SCRIPT_MARK) {
        crate::card::reading()
    } else if expression.contains("RTCPeerConnection") {
        // The candidates of a tab without the microphone's permission: the local address is hidden by a name.
        json!(["candidate:1 1 udp 2113937151 5b4e.local 51000 typ host generation 0"])
    } else {
        Value::Null
    };
    let kind = if result.is_null() {
        "undefined"
    } else {
        "object"
    };
    json!({"value": result, "type": kind})
}
