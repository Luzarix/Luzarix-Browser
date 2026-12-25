//! `element.*` of `lba/1`: actions on an element. The engine tells where the element is and how a press reaches it
//! (`element.locate`); what follows is native input a person could have made, played by the profile's behaviour:
//! [`target`] waits, scrolls with the wheel and points, the other modules press, type, choose and give files.

mod choice;
pub(super) mod files;
mod image;
mod pointing;
mod select;
mod spot;
mod standing;
mod target;
mod typing;

use std::sync::Arc;

use lb_api::common::selectors::{ElementLocator, ElementTarget, PageId, ProfileSelector};
use lb_api::methods::element;
use lb_rpc::Method;
use lb_server::MethodTable;

use crate::errors::ApiResult;
use crate::service::Service;
use target::Target;

pub(super) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    on::<element::click::ElementClick, _>(table, service, pointing::click);
    on::<element::hover::ElementHover, _>(table, service, pointing::hover);
    on::<element::focus::ElementFocus, _>(table, service, pointing::focus);
    on::<element::scroll_into_view::ElementScrollIntoView, _>(table, service, pointing::show);
    on::<element::type_text::ElementType, _>(table, service, typing::type_text);
    on::<element::select::ElementSelect, _>(table, service, select::select);
    on::<element::upload::ElementUpload, _>(table, service, files::upload);
    on::<element::screenshot::ElementScreenshot, _>(table, service, image::screenshot);
}

fn on<M, F>(
    table: &mut MethodTable,
    service: &Arc<Service>,
    handler: fn(Arc<Service>, M::Params) -> F,
) where
    M: Method + 'static,
    M::Params: 'static,
    F: Future<Output = ApiResult<M::Result>> + Send + 'static,
{
    let service = service.clone();
    table.register::<M, _, _>(move |_context, params| handler(service.clone(), params));
}

/// The element `element` names on a page of `profile`.
fn target(
    service: Arc<Service>,
    profile: ProfileSelector,
    page: Option<PageId>,
    element: ElementLocator,
) -> Target {
    let named = ElementTarget {
        profile,
        page,
        element,
    };
    Target::new(service, named)
}
