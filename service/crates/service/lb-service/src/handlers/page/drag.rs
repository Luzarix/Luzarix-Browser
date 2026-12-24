//! `input.drag`: a drag as a person makes it — the button pressed on the start point, the way, a rest over the target —
//! played by the engine as one `input.schedule`; files come into the page's window first (`input.carry` of `lbc/1`).

use std::sync::Arc;

use lb_api::common::input::MouseButton;
use lb_api::common::selectors::PageId;
use lb_api::methods::input::drag::{DragParams, InputDrag};
use lb_control::carry::{CarryParams, InputCarry};
use lb_humanize::Point;
use lb_rpc::Empty;
use lb_server::MethodTable;

use super::action::{self, Action};
use super::elements::files;
use super::forward::call;
use crate::errors::ApiResult;
use crate::service::Service;

/// Width of a target the call does not describe, CSS px.
const TARGET_WIDTH: f64 = 24.0;

pub(super) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<InputDrag, _, _>(move |_, params| {
        let service = service.clone();
        async move { drag(&service, params).await }
    });
}

async fn drag(service: &Service, params: DragParams) -> ApiResult<Empty> {
    files::check(&params.files)?;
    let mut action = action::begin(service, &params.profile, params.humanize)?;
    let to = Point::at(params.to.x, params.to.y);
    if params.files.is_empty() {
        let from = Point::at(params.from.x, params.from.y);
        action.schedule.drag(from, to, TARGET_WIDTH, params.button);
        return play(service, action, params.page.as_ref()).await;
    }
    // From a file manager above the page: the pointer comes in over the upper edge.
    let edge = Point::at(params.to.x * 0.9, 0.0);
    let carry = CarryParams {
        profile: params.profile,
        page: params.page.clone(),
        files: params.files,
        x: edge.x,
        y: edge.y,
    };
    call::<InputCarry>(service, &carry).await?;
    action.schedule.enter_at(edge);
    action.schedule.drop_at(to, TARGET_WIDTH, MouseButton::Left);
    play(service, action, params.page.as_ref()).await
}

async fn play(service: &Service, action: Action, page: Option<&PageId>) -> ApiResult<Empty> {
    action.play(service, page).await?;
    Ok(Empty {})
}
