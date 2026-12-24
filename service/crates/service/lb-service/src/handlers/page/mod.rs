//! The page-level methods of `pages`, `input`, `clipboard`, `frames`, `dialogs`, `downloads`, `permissions`,
//! `cookies`, `storage`, `tracer`, `element`, `network` and `script.evaluate`: passed on to the profile's engine
//! ([`forward`]), except pointer, text and wheel input of profiles with natural behaviour, which become an
//! `input.schedule` played by the engine ([`natural`]), drags, always such a schedule ([`drag`]), actions on elements, made of such schedules ([`elements`]),
//! frame deliveries and the request log, which end with the connection that asked ([`frames`], [`network_log`],
//! [`held`]), and cookie text, which the service reads and writes
//! ([`cookies`]).

mod action;
mod cookies;
mod drag;
mod elements;
mod forward;
mod frames;
mod held;
mod marks;
mod natural;
mod network_log;
mod snapshots;
mod tracer;

use std::sync::Arc;

use lb_api::methods::{
    clipboard, cookies as cookie_methods, dialogs, downloads, input, pages, permissions, script,
    storage,
};
use lb_server::MethodTable;

use crate::service::Service;
use forward::forward;

pub(super) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    register_pages(table, service);
    forward::<input::key::InputKey>(table, service);
    forward::<input::touch::InputTouch>(table, service);
    forward::<input::schedule::InputSchedule>(table, service);
    natural::register(table, service);
    drag::register(table, service);
    forward::<clipboard::get::ClipboardGet>(table, service);
    forward::<clipboard::set::ClipboardSet>(table, service);
    frames::register(table, service);
    forward::<dialogs::answer::DialogsAnswer>(table, service);
    forward::<downloads::list::DownloadsList>(table, service);
    forward::<downloads::set_dir::DownloadsSetDir>(table, service);
    forward::<downloads::cancel::DownloadsCancel>(table, service);
    forward::<permissions::set::PermissionsSet>(table, service);
    forward::<cookie_methods::get::CookiesGet>(table, service);
    forward::<cookie_methods::set::CookiesSet>(table, service);
    forward::<cookie_methods::delete::CookiesDelete>(table, service);
    cookies::register(table, service);
    forward::<storage::clear::StorageClear>(table, service);
    forward::<script::evaluate::ScriptEvaluate>(table, service);
    tracer::register(table, service);
    elements::register(table, service);
    network_log::register(table, service);
    held::release_with_connection(service);
}

fn register_pages(table: &mut MethodTable, service: &Arc<Service>) {
    forward::<pages::list::PagesList>(table, service);
    forward::<pages::open::PagesOpen>(table, service);
    forward::<pages::close::PagesClose>(table, service);
    forward::<pages::activate::PagesActivate>(table, service);
    forward::<pages::navigate::PagesNavigate>(table, service);
    forward::<pages::reload::PagesReload>(table, service);
    forward::<pages::back::PagesBack>(table, service);
    forward::<pages::forward::PagesForward>(table, service);
    forward::<pages::resize::PagesResize>(table, service);
    forward::<pages::screenshot::PagesScreenshot>(table, service);
    forward::<pages::pdf::PagesPdf>(table, service);
}
