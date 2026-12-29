//! `element.upload`: a click that opens the page's file dialog, and the files as if chosen in it. The dialog itself
//! never appears (`docs/reference/control.md`, `element.files`).

use std::path::Path;
use std::sync::Arc;

use lb_api::ErrorKind;
use lb_api::common::delivery::FilePath;
use lb_api::common::input::MouseButton;
use lb_api::common::selectors::{ElementLocator, Query};
use lb_api::methods::element::upload::UploadParams;
use lb_control::element::{ElementFiles, FilesParams};
use lb_rpc::Empty;

use super::standing::Need;
use super::target;
use super::target::{Target, not_actionable};
use crate::errors::{ApiResult, error};
use crate::handlers::page::forward::call;
use crate::service::Service;

/// Time a page has to open its dialog after the click, ms.
const DIALOG_WAIT_MS: u32 = 5_000;
/// Median time a person takes to choose files, ms.
const CHOOSING_MS: f64 = 2_600.0;

pub(super) async fn upload(service: Arc<Service>, params: UploadParams) -> ApiResult<Empty> {
    check(&params.files)?;
    let target = opener(target(service, params.profile, params.page, params.element)).await?;
    let clicked = target.click(Need::Press, MouseButton::Left, 1, &[]);
    let (_, action) = clicked.await?;
    let mut choosing = target.begin()?.schedule;
    choosing.pause(CHOOSING_MS);
    let files = FilesParams {
        profile: target.named.profile.clone(),
        page: target.named.page.clone(),
        files: params.files,
        wait_ms: Some(DIALOG_WAIT_MS),
        choosing_ms: Some(choosing.duration_ms() as u32),
    };
    // The files are ready before the click: the dialog it opens is never shown.
    let given = call::<ElementFiles>(&target.service, &files);
    let (given, played) = tokio::join!(given, target.play(action));
    played?;
    if given?.answered {
        return Ok(Empty {});
    }
    Err(not_actionable("not one that opens a file dialog"))
}

/// Every file is there.
pub(in crate::handlers::page) fn check(files: &[FilePath]) -> ApiResult<()> {
    for file in files {
        if !Path::new(&file.0).is_file() {
            return Err(
                error(ErrorKind::NotFound, "no such file on this computer").with_detail(&*file.0)
            );
        }
    }
    Ok(())
}

/// Pages often hide the file input and show its label: the label is what a person clicks then.
async fn opener(input: Target) -> ApiResult<Target> {
    let Ok(found) = input.locate().await else {
        return Ok(input);
    };
    let node = &found.node;
    let hidden_input = node.tag.as_deref() == Some("input") && node.geometry.is_none();
    let Some(id) = node.attributes.get("id").filter(|_| hidden_input) else {
        return Ok(input);
    };
    let id = id.replace('\\', "\\\\").replace('"', "\\\"");
    let labels = format!("label[for=\"{id}\"], label:has([id=\"{id}\"])");
    let mut named = input.named.clone();
    named.element = ElementLocator::Query(Query::Css(labels));
    let label = Target::new(input.service.clone(), named);
    let shown = label.locate().await.is_ok();
    Ok(if shown { label } else { input })
}
