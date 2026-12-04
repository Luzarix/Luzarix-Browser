//! `input.*`, `clipboard.*` and `element.*`: input is recorded (see `fake:inputs`), elements always succeed.

use lb_api::methods::clipboard::content::ClipboardContent;
use lb_api::methods::input::schedule::{ScheduleParams, ScheduleResult};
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
        "input.mouse" | "input.key" | "input.text" | "input.wheel" | "input.touch"
        | "input.move_to" | "input.drag" => {
            context
                .inputs
                .push(json!({"method": method, "params": params}));
            Ok(json!({}))
        }
        "input.schedule" => parse::<ScheduleParams>(params.clone()).map(|schedule| {
            context
                .inputs
                .push(json!({"method": method, "params": params}));
            let duration = schedule.events.last().map_or(0, |e| e.at_ms);
            value(ScheduleResult {
                played: schedule.events.len() as u32,
                duration_ms: duration,
            })
        }),
        "clipboard.get" => Ok(value(ClipboardContent {
            text: context.clipboard.clone(),
            html: None,
        })),
        "clipboard.set" => {
            context.clipboard = params["content"]["text"].as_str().map(str::to_string);
            Ok(json!({}))
        }
        "element.click" | "element.type" | "element.hover" | "element.focus" | "element.upload" => {
            context
                .inputs
                .push(json!({"method": method, "params": params}));
            Ok(json!({}))
        }
        "element.select" => Ok(json!({"selected": params["values"].clone()})),
        "element.scroll_into_view" => {
            Ok(json!({"rect": {"x": 0.0, "y": 0.0, "width": 10.0, "height": 10.0}}))
        }
        _ => return unsupported(method),
    };
    Outcome::plain(result)
}
