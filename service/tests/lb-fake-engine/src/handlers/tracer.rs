//! `tracer.*` from the recorded page models.

use lb_api::methods::tracer::snapshot::{SnapshotFormat, SnapshotParams, SnapshotResult};
use lb_tracer_model::text_form;
use serde_json::{Value, json};

use super::{parse, value};
use crate::dispatch::{Outcome, not_found, unsupported};
use crate::fixtures::page_model;
use crate::state::Engine;

pub(crate) fn call(engine: &mut Engine, method: &str, params: Value) -> Outcome {
    match method {
        "tracer.snapshot" => Outcome::plain(snapshot(engine, params)),
        "tracer.watch" => Outcome::plain(Ok(json!({"watch": "w1"}))),
        "tracer.unwatch" => Outcome::plain(Ok(json!({}))),
        "tracer.query" => Outcome::plain(Ok(json!({"nodes": []}))),
        "tracer.at_point" => Outcome::plain(Ok(json!({}))),
        _ => unsupported(method),
    }
}

fn snapshot(engine: &mut Engine, params: Value) -> Result<Value, lb_api::ErrorObject> {
    let p: SnapshotParams = parse(params)?;
    let context = engine
        .context(&p.profile.0)
        .ok_or_else(|| not_found("context"))?;
    let page = context
        .pages
        .iter()
        .find(|pg| p.page.as_ref().map_or(pg.active, |id| pg.id == *id))
        .ok_or_else(|| not_found("page"))?;
    let model =
        page_model(&page.url).ok_or_else(|| not_found("recorded page model for this URL"))?;
    let revision = model.revision;
    let result = match p.format {
        SnapshotFormat::Text => SnapshotResult {
            revision,
            model: None,
            text: Some(text_form::format(&model)),
            marks: None,
        },
        SnapshotFormat::Json => SnapshotResult {
            revision,
            model: Some(model),
            text: None,
            marks: None,
        },
    };
    Ok(value(result))
}
