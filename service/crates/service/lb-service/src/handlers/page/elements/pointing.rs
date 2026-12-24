//! `element.click`, `element.hover`, `element.focus` and `element.scroll_into_view`.

use std::sync::Arc;

use lb_api::common::input::MouseButton;
use lb_api::common::selectors::ElementTarget;
use lb_api::methods::element::click::ClickParams;
use lb_api::methods::element::scroll_into_view::ElementBox;
use lb_rpc::Empty;

use super::standing::Need;
use super::target;
use super::target::{Target, not_actionable};
use crate::errors::ApiResult;
use crate::service::Service;

/// Most Tab presses on the way to an element.
const MOST_TABS: usize = 100;

pub(super) async fn click(service: Arc<Service>, params: ClickParams) -> ApiResult<Empty> {
    let target =
        target(service, params.profile, params.page, params.element).within(params.timeout_ms);
    let count = params.click_count.unwrap_or(1);
    let clicked = target.click(Need::Press, params.button, count, &params.modifiers);
    let (_, action) = clicked.await?;
    target.play(action).await?;
    Ok(Empty {})
}

pub(super) async fn hover(service: Arc<Service>, named: ElementTarget) -> ApiResult<Empty> {
    Target::new(service, named).point_at(Need::Pointer).await?;
    Ok(Empty {})
}

pub(super) async fn show(service: Arc<Service>, named: ElementTarget) -> ApiResult<ElementBox> {
    let found = Target::new(service, named).reach(Need::View).await?;
    let place = found.node.geometry.map(|geometry| geometry.viewport);
    place
        .map(|rect| ElementBox { rect })
        .ok_or_else(|| not_actionable("hidden"))
}

/// A click for a text field; Tab for anything else, where a click would do more than focus it.
pub(super) async fn focus(service: Arc<Service>, named: ElementTarget) -> ApiResult<Empty> {
    let target = Target::new(service, named);
    let found = target.reach(Need::Press).await?;
    if found.node.state.focused {
        return Ok(Empty {});
    }
    if found.node.state.editable {
        let clicked = target.click(Need::Press, MouseButton::Left, 1, &[]);
        let (_, action) = clicked.await?;
        target.play(action).await?;
        return Ok(Empty {});
    }
    for _ in 0..MOST_TABS {
        let mut action = target.begin()?;
        action.schedule.pause(150.0);
        action.schedule.press_key("Tab", None);
        target.play(action).await?;
        if target.locate().await?.node.state.focused {
            return Ok(Empty {});
        }
    }
    Err(not_actionable("out of reach of the Tab key"))
}
