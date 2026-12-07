//! `element.*`: the element is found in the recorded model of the page (`not_found` when it is not there); actions
//! are recorded with the node and the point they aim at (see `fake:inputs`), as the engine's native input would play
//! them.

use lb_api::ErrorObject;
use lb_api::common::selectors::ElementLocator;
use lb_api::methods::element::screenshot::ElementScreenshotParams;
use lb_api::methods::element::scroll_into_view::ElementBox;
use lb_api::methods::element::select::{SelectParams, SelectResult};
use lb_tracer_model::geometry::Rect;
use lb_tracer_model::node::Node;
use serde_json::{Value, json};

use super::{page_output, parse, tracer, value};
use crate::dispatch::{Outcome, not_found, unsupported};
use crate::model_lookup;
use crate::state::Engine;

pub(crate) fn call(engine: &mut Engine, method: &str, params: Value) -> Outcome {
    if !KNOWN.contains(&method) {
        return unsupported(method);
    }
    Outcome::plain(target(engine, &params).and_then(|node| act(engine, method, params, &node)))
}

const KNOWN: [&str; 8] = [
    "element.click",
    "element.type",
    "element.hover",
    "element.focus",
    "element.upload",
    "element.select",
    "element.scroll_into_view",
    "element.screenshot",
];

/// The node `params.element` names on the page `params` names.
fn target(engine: &mut Engine, params: &Value) -> Result<Node, ErrorObject> {
    let locator: ElementLocator = parse(params["element"].clone())?;
    let profile = params["profile"].as_str().unwrap_or_default().to_string();
    let model = tracer::model_of(engine, &profile, params["page"].as_str())?;
    model_lookup::resolve(&model, &locator)
        .cloned()
        .ok_or_else(|| not_found("element"))
}

fn rect(node: &Node) -> Rect {
    node.geometry.as_ref().map(|g| g.viewport).unwrap_or(Rect {
        x: 0.0,
        y: 0.0,
        width: 0.0,
        height: 0.0,
    })
}

fn act(
    engine: &mut Engine,
    method: &str,
    params: Value,
    node: &Node,
) -> Result<Value, ErrorObject> {
    let profile = params["profile"].as_str().unwrap_or_default().to_string();
    let r = rect(node);
    match method {
        "element.click" | "element.type" | "element.hover" | "element.focus" | "element.upload" => {
            let context = engine
                .context(&profile)
                .ok_or_else(|| not_found("context"))?;
            context.inputs.push(json!({
                "method": method, "params": params, "ref": node.node_ref,
                "point": {"x": r.x + r.width / 2.0, "y": r.y + r.height / 2.0},
            }));
            Ok(json!({}))
        }
        "element.select" => {
            parse::<SelectParams>(params).map(|p| value(SelectResult { selected: p.values }))
        }
        "element.scroll_into_view" => Ok(value(ElementBox { rect: r })),
        "element.screenshot" => {
            parse::<ElementScreenshotParams>(params).and_then(|p| page_output::png(&p.to, p.format))
        }
        _ => Ok(json!({})),
    }
}
