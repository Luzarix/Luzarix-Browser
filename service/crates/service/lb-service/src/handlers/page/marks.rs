//! The picture of `tracer.snapshot` with `marks`: a box around each element that can be acted on and seen, labelled
//! with the element's `ref`. The engine draws the boxes over its copy of the viewport; the page has none.

use lb_api::common::delivery::{Delivery, ImageFormat, ImageResult};
use lb_api::common::geometry::Rect;
use lb_api::common::selectors::{PageId, ProfileSelector};
use lb_control::marked::{MarkedParams, PageMark, PagesMarked};
use lb_tracer_model::{Node, PageModel};

use super::forward::call;
use crate::errors::ApiResult;
use crate::service::Service;

/// The picture of `page` with the boxes of `model`.
pub(super) async fn picture(
    service: &Service,
    profile: ProfileSelector,
    page: Option<PageId>,
    model: &PageModel,
) -> ApiResult<ImageResult> {
    let params = MarkedParams {
        profile,
        page,
        marks: model.nodes.iter().filter_map(|n| mark(n, model)).collect(),
        // A picture of a page full of photographs has to stay under the message limit.
        format: ImageFormat::Webp,
        to: Delivery::Inline,
    };
    call::<PagesMarked>(service, &params).await
}

/// The box of `node`, cut to the viewport; none for what cannot be acted on, or is covered or out of view.
fn mark(node: &Node, model: &PageModel) -> Option<PageMark> {
    let geometry = node.geometry.filter(|place| !place.occluded)?;
    if node.actions.is_empty() || geometry.visible_ratio <= 0.0 {
        return None;
    }
    let whole = geometry.viewport;
    let (x, y) = (whole.x.max(0.0), whole.y.max(0.0));
    let place = Rect {
        x,
        y,
        width: (whole.x + whole.width).min(model.viewport.width) - x,
        height: (whole.y + whole.height).min(model.viewport.height) - y,
    };
    (place.width > 0.0 && place.height > 0.0).then(|| PageMark {
        label: node.node_ref.0.clone(),
        place,
    })
}
