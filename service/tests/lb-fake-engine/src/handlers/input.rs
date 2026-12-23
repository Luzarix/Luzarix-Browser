//! `input.*` and `clipboard.*`: input is recorded (see `fake:inputs`).

use lb_api::methods::clipboard::content::ClipboardContent;
use lb_api::methods::input::schedule::{ScheduleParams, ScheduleResult};
use serde_json::{Value, json};

use super::{parse, value};
use crate::dispatch::{Outcome, not_found, unsupported};
use crate::fixtures::page_model;
use crate::state::Engine;

pub(crate) fn call(engine: &mut Engine, method: &str, params: Value) -> Outcome {
    let profile = params["profile"].as_str().unwrap_or_default().to_string();
    let Some(context) = engine.context(&profile) else {
        return Outcome::plain(Err(not_found("context")));
    };
    let result = match method {
        "input.mouse" | "input.key" | "input.text" | "input.wheel" | "input.touch"
        | "input.move_to" | "input.drag" | "input.carry" => {
            context
                .inputs
                .push(json!({"method": method, "params": params}));
            Ok(json!({}))
        }
        "input.schedule" => parse::<ScheduleParams>(params.clone()).map(|schedule| {
            let shown = context.pages.iter().find(|page| page.active);
            if let Some(model) = shown.and_then(|page| page_model(&page.url)) {
                for event in &schedule.events {
                    context.view.take(&model, &event.event);
                }
            }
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
        _ => return unsupported(method),
    };
    Outcome::plain(result)
}
