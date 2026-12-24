//! `element.locate` and `element.files` on a recorded page: the element where scrolling has brought it, pressable
//! when it is in view and nothing covers it, with the options of its list; a file dialog is always there to take
//! files (they are recorded, see `fake:inputs`).

use lb_api::ErrorObject;
use lb_api::common::geometry::Rect;
use lb_api::common::selectors::ElementTarget;
use lb_control::element::{FilesGiven, FilesParams, Located, PressSpot};
use lb_tracer_model::node::Node;
use lb_tracer_model::page::Viewport;
use serde_json::{Value, json};

use super::{parse, tracer, value};
use crate::dispatch::{Outcome, not_found, unsupported};
use crate::model_lookup;
use crate::state::Engine;

pub(crate) fn call(engine: &mut Engine, method: &str, params: Value) -> Outcome {
    Outcome::plain(match method {
        "element.locate" => parse::<ElementTarget>(params).and_then(|p| locate(engine, &p)),
        "element.files" => files(engine, params),
        _ => return unsupported(method),
    })
}

fn locate(engine: &mut Engine, target: &ElementTarget) -> Result<Value, ErrorObject> {
    let profile = &target.profile.0;
    let page = target.page.as_ref().map(|id| id.0.as_str());
    let model = tracer::model_of(engine, profile, page)?;
    let found = model_lookup::resolve(&model, &target.element);
    let mut node = found.cloned().ok_or_else(|| not_found("element"))?;
    node.selectors.clear();
    let context = engine
        .context(profile)
        .ok_or_else(|| not_found("context"))?;
    if let Some(geometry) = &mut node.geometry {
        geometry.viewport.y -= context.view.scrolled;
    }
    Ok(value(Located {
        press: press_spot(&node, &model.viewport),
        options: context.view.options(&model, &node),
        viewport: model.viewport,
        scroller: None,
        node,
    }))
}

/// The middle of the element when it is in view and nothing covers it.
fn press_spot(node: &Node, viewport: &Viewport) -> Option<PressSpot> {
    let geometry = node.geometry.as_ref().filter(|g| !g.occluded)?;
    let place = geometry.viewport;
    let (x, y) = (place.x + place.width / 2.0, place.y + place.height / 2.0);
    let shown = x > 0.0 && y > 0.0 && x < viewport.width && y < viewport.height;
    shown.then_some(PressSpot {
        x,
        y,
        area: Rect {
            x: place.x + place.width / 4.0,
            y: place.y + place.height / 4.0,
            width: place.width / 2.0,
            height: place.height / 2.0,
        },
    })
}

fn files(engine: &mut Engine, params: Value) -> Result<Value, ErrorObject> {
    let given: FilesParams = parse(params.clone())?;
    let context = engine
        .context(&given.profile.0)
        .ok_or_else(|| not_found("context"))?;
    context
        .inputs
        .push(json!({"method": "element.files", "params": params}));
    Ok(value(FilesGiven { answered: true }))
}
