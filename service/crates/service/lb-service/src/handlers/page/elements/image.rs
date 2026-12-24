//! `element.screenshot`: the element's part of the page's own picture, after it was scrolled into view.

use std::sync::Arc;

use lb_api::common::delivery::ImageResult;
use lb_api::methods::element::screenshot::ElementScreenshotParams;
use lb_api::methods::pages::screenshot::{PagesScreenshot, ScreenshotParams};

use super::standing::{Need, in_viewport};
use super::target;
use super::target::not_actionable;
use crate::errors::ApiResult;
use crate::handlers::page::forward::call;
use crate::service::Service;

pub(super) async fn screenshot(
    service: Arc<Service>,
    params: ElementScreenshotParams,
) -> ApiResult<ImageResult> {
    let target = target(service, params.profile, params.page, params.element);
    let found = target.reach(Need::View).await?;
    let place = found.node.geometry.as_ref().map(|g| g.viewport);
    let clip = place
        .and_then(|place| in_viewport(place, &found))
        .ok_or_else(|| not_actionable("out of view"))?;
    let picture = ScreenshotParams {
        profile: target.named.profile.clone(),
        page: target.named.page.clone(),
        full_page: false,
        clip: Some(clip),
        format: params.format,
        quality: None,
        to: params.to,
    };
    call::<PagesScreenshot>(&target.service, &picture).await
}
