//! `tracer.*` from the recorded page models: snapshots, queries, hit tests and diffs of the active (or named) page.

use lb_api::methods::tracer::at_point::{AtPointParams, NodeAtPoint};
use lb_api::methods::tracer::diff::{DiffParams, DiffResult};
use lb_api::methods::tracer::query::{QueryParams, QueryResult};
use lb_api::methods::tracer::snapshot::{SnapshotFormat, SnapshotParams, SnapshotResult};
use lb_api::methods::tracer::watch::{WatchId, WatchParams, WatchResult};
use lb_tracer_model::{ModelDiff, PageModel, text_form};
use serde_json::{Value, json};

use super::{parse, value};
use crate::dispatch::{Outcome, not_found, unsupported};
use crate::fixtures::page_model;
use crate::model_lookup;
use crate::state::Engine;

/// Default and largest number of nodes a query returns.
const QUERY_LIMIT: u32 = 100;

pub(crate) fn call(engine: &mut Engine, method: &str, params: Value) -> Outcome {
    let result = match method {
        "tracer.snapshot" => parse(params).and_then(|p| snapshot(engine, p)),
        "tracer.query" => parse::<QueryParams>(params).and_then(|p| {
            let model = model_of(
                engine,
                &p.profile.0,
                p.page.as_ref().map(|id| id.0.as_str()),
            )?;
            let limit = p.limit.unwrap_or(QUERY_LIMIT) as usize;
            let nodes = model_lookup::find(&model, &p.query, limit)
                .into_iter()
                .cloned()
                .collect();
            Ok(value(QueryResult { nodes }))
        }),
        "tracer.at_point" => parse::<AtPointParams>(params).and_then(|p| {
            let model = model_of(
                engine,
                &p.profile.0,
                p.page.as_ref().map(|id| id.0.as_str()),
            )?;
            let node = model_lookup::at_point(&model, p.x, p.y).cloned();
            Ok(value(NodeAtPoint { node }))
        }),
        "tracer.diff" => parse::<DiffParams>(params).and_then(|p| {
            let model = model_of(
                engine,
                &p.profile.0,
                p.page.as_ref().map(|id| id.0.as_str()),
            )?;
            Ok(value(diff(&model, p.since)))
        }),
        "tracer.watch" => parse::<WatchParams>(params).and_then(|p| {
            model_of(
                engine,
                &p.profile.0,
                p.page.as_ref().map(|id| id.0.as_str()),
            )?;
            Ok(value(WatchResult {
                watch: WatchId("w1".into()),
            }))
        }),
        "tracer.unwatch" => Ok(json!({})),
        _ => return unsupported(method),
    };
    Outcome::plain(result)
}

/// The recorded model of the active page of `profile`, or of `page`.
pub(crate) fn model_of(
    engine: &mut Engine,
    profile: &str,
    page: Option<&str>,
) -> Result<PageModel, lb_api::ErrorObject> {
    let context = engine
        .context(profile)
        .ok_or_else(|| not_found("context"))?;
    let shown = context
        .pages
        .iter()
        .find(|pg| page.map_or(pg.active, |id| pg.id.0 == id))
        .ok_or_else(|| not_found("page"))?;
    page_model(&shown.url).ok_or_else(|| not_found("recorded page model for this URL"))
}

/// A recorded page does not change: nothing since its revision; from an older or unknown one, start again.
fn diff(model: &PageModel, since: u64) -> DiffResult {
    let reset = since != model.revision;
    DiffResult {
        revision: model.revision,
        diff: ModelDiff {
            from: since,
            to: model.revision,
            reset,
            url: reset.then(|| model.url.clone()),
            title: reset.then(|| model.title.clone()),
            frames_added: Vec::new(),
            frames_removed: Vec::new(),
            added: Vec::new(),
            changed: Vec::new(),
            removed: Vec::new(),
        },
    }
}

fn snapshot(engine: &mut Engine, p: SnapshotParams) -> Result<Value, lb_api::ErrorObject> {
    let model = model_of(
        engine,
        &p.profile.0,
        p.page.as_ref().map(|id| id.0.as_str()),
    )?;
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
