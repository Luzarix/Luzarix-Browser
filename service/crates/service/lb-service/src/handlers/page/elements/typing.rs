//! `element.type`: a click into the field, the caret or the selection placed with the keyboard, then the text.

use std::sync::Arc;

use lb_api::common::input::{Modifier, MouseButton};
use lb_api::methods::element::type_text::TypeParams;
use lb_rpc::Empty;
use lb_tracer_model::node::Node;

use super::standing::Need;
use super::target;
use crate::errors::ApiResult;
use crate::handlers::page::action::Action;
use crate::service::Service;

pub(super) async fn type_text(service: Arc<Service>, params: TypeParams) -> ApiResult<Empty> {
    let target = target(service, params.profile, params.page, params.element)
        .within(params.timeout_ms)
        .humanized(params.humanize);
    let clicked = target.click(Need::Text, MouseButton::Left, 1, &[]);
    let (found, mut action) = clicked.await?;
    action.schedule.pause(220.0);
    if !is_empty(&found.node) {
        if params.clear {
            action.schedule.press_key("a", Some(action.command));
            action.schedule.pause(130.0);
            action.schedule.press_key("Backspace", None);
        } else {
            caret_to_end(&mut action, &found.node);
        }
        action.schedule.pause(200.0);
    }
    action.schedule.type_text(&params.text, false);
    target.play(action).await?;
    Ok(Empty {})
}

/// A field without text. An editable element of another kind does not tell its text.
fn is_empty(node: &Node) -> bool {
    let field = matches!(node.tag.as_deref(), Some("input" | "textarea"));
    field && node.state.value.as_deref().unwrap_or_default().is_empty()
}

/// The click left the caret where it hit the text; new text goes after what is there.
fn caret_to_end(action: &mut Action, node: &Node) {
    let one_line = node.tag.as_deref() == Some("input");
    let (key, held) = match (action.command, one_line) {
        (Modifier::Meta, _) => ("ArrowDown", Some(Modifier::Meta)),
        (_, true) => ("End", None),
        (command, false) => ("End", Some(command)),
    };
    action.schedule.press_key(key, held);
}
