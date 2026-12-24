//! `element.select`: the list is opened by a click and the options are chosen with the keyboard ([`super::choice`]);
//! then the list is asked what it has taken.

use std::sync::Arc;
use std::time::Duration;

use lb_api::ErrorObject;
use lb_api::common::input::MouseButton;
use lb_api::methods::element::select::{SelectParams, SelectResult};
use lb_control::element::Located;

use super::choice::{Step, chosen, list_steps, menu_steps, wanted};
use super::standing::Need;
use super::target;
use super::target::not_actionable;
use crate::errors::{ApiResult, invalid};
use crate::handlers::page::action::Action;
use crate::service::Service;

/// Tries to make the list take the choice.
const TRIES: usize = 3;
/// Time a menu needs to open and take keys, ms.
const OPENING_MS: f64 = 250.0;
/// Time the page has to take the choice.
const TAKING: Duration = Duration::from_millis(120);

pub(super) async fn select(service: Arc<Service>, params: SelectParams) -> ApiResult<SelectResult> {
    let target =
        target(service, params.profile, params.page, params.element).within(params.timeout_ms);
    for _ in 0..TRIES {
        let found = target.reach(Need::Press).await?;
        let positions = positions(&found, &params.values)?;
        if chosen(&found.options) == positions {
            return Ok(result(&found, &positions));
        }
        let clicked = target.click(Need::Press, MouseButton::Left, 1, &[]);
        let (_, mut action) = clicked.await?;
        action.schedule.wait(OPENING_MS);
        choose(&mut action, &found, &positions);
        target.play(action).await?;
        tokio::time::sleep(TAKING).await;
    }
    let found = target.locate().await?;
    let positions = positions(&found, &params.values)?;
    if chosen(&found.options) == positions {
        return Ok(result(&found, &positions));
    }
    Err(not_actionable("a list that does not keep the choice"))
}

fn positions(found: &Located, values: &[String]) -> Result<Vec<usize>, ErrorObject> {
    if found.options.is_empty() {
        return Err(invalid("element", "the element is not a <select>"));
    }
    if values.is_empty() {
        return Err(invalid("values", "no option to choose"));
    }
    let positions = wanted(&found.options, values)?;
    if positions.len() > 1 && !is_open(found) {
        return Err(invalid("values", "the list takes one choice"));
    }
    Ok(positions)
}

/// A list that shows its options in the page, not a menu.
fn is_open(found: &Located) -> bool {
    found.node.role == "listbox"
}

fn choose(action: &mut Action, found: &Located, positions: &[usize]) {
    let steps = if is_open(found) {
        list_steps(&found.options, positions)
    } else {
        menu_steps(&found.options, positions[0], action.natural)
    };
    for step in steps {
        action.schedule.pause(140.0);
        match step {
            Step::Key(key) => action.schedule.press_key(key, None),
            Step::Held(key) => action.schedule.press_key(key, Some(action.command)),
            Step::Letters(text) => action.schedule.type_text(&text, false),
        }
    }
}

fn result(found: &Located, positions: &[usize]) -> SelectResult {
    let value = |index: &usize| found.options[*index].value.clone();
    SelectResult {
        selected: positions.iter().map(value).collect(),
    }
}
