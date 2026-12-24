//! `pages.*` (resize, screenshot and PDF in [`super::page_output`]).

use lb_api::common::selectors::{PageId, PageTarget};
use lb_api::methods::pages::info::{PageInfo, PageRef};
use lb_api::methods::pages::list::PageList;
use lb_api::methods::pages::navigate::NavigateParams;
use lb_api::methods::pages::navigation::NavigationResult;
use lb_api::methods::pages::open::PageOpenParams;
use lb_api::{ErrorKind, ErrorObject};
use serde_json::{Value, json};

use super::page_requests::document_requests;
use super::{parse, value};
use crate::dispatch::{Outcome, not_found, unsupported};
use crate::fixtures::title;
use crate::page_view::PageView;
use crate::state::{Context, Engine};

/// Adds a page to a context and makes it active, unless it opens in the background of another.
pub(crate) fn add_page(context: &mut Context, url: &str, background: bool) -> PageInfo {
    context.next_page += 1;
    let active = !background || context.pages.is_empty();
    if active {
        context
            .pages
            .iter_mut()
            .for_each(|page| page.active = false);
    }
    let page = PageInfo {
        id: PageId(format!("p{}", context.next_page)),
        url: url.to_string(),
        title: title(url),
        active,
        loading: false,
        opener: None,
    };
    context.pages.push(page.clone());
    page
}

/// Closes a page; the one after it (or the last one) becomes active when it was the active one, as in a browser.
fn close(context: &mut Context, id: &PageId) {
    let Some(at) = context.pages.iter().position(|page| page.id == *id) else {
        return;
    };
    let closed = context.pages.remove(at);
    let next = at.min(context.pages.len().saturating_sub(1));
    if let Some(page) = context.pages.get_mut(next).filter(|_| closed.active) {
        page.active = true;
    }
}

pub(crate) fn call(engine: &mut Engine, method: &str, params: Value) -> Outcome {
    match method {
        "pages.list" => with_profile(engine, &params, |c| {
            Ok(value(PageList {
                pages: c.pages.clone(),
            }))
        }),
        "pages.open" => open(engine, params),
        "pages.navigate" => navigate(engine, params),
        "pages.close" => with_ref(engine, params, |c, id| {
            close(c, &id);
            Ok(json!({}))
        }),
        "pages.activate" => with_ref(engine, params, |c, id| {
            c.pages.iter_mut().for_each(|p| p.active = p.id == id);
            c.pages
                .iter()
                .find(|p| p.id == id)
                .map(value)
                .ok_or_else(|| not_found("page"))
        }),
        "pages.reload" | "pages.back" | "pages.forward" => target_page(engine, params, |page| {
            Ok(value(NavigationResult {
                page: page.clone(),
                status: Some(200),
            }))
        }),
        "pages.marked" => {
            let request = params.clone();
            if let Some(context) = engine.context(params["profile"].as_str().unwrap_or_default()) {
                context
                    .inputs
                    .push(json!({"method": method, "params": params}));
            }
            target_page(engine, params, move |_| {
                super::page_output::call(method, request)
            })
        }
        "pages.resize" | "pages.screenshot" | "pages.pdf" => {
            let request = params.clone();
            target_page(engine, params, move |_| {
                super::page_output::call(method, request)
            })
        }
        _ => unsupported(method),
    }
}

fn with_profile(
    engine: &mut Engine,
    params: &Value,
    f: impl FnOnce(&mut Context) -> Result<Value, lb_api::ErrorObject>,
) -> Outcome {
    let profile = params["profile"].as_str().unwrap_or_default();
    Outcome::plain(
        engine
            .context(profile)
            .ok_or_else(|| not_found("context"))
            .and_then(f),
    )
}

fn with_ref(
    engine: &mut Engine,
    params: Value,
    f: impl FnOnce(&mut Context, PageId) -> Result<Value, lb_api::ErrorObject>,
) -> Outcome {
    let target: PageRef = match parse(params) {
        Ok(target) => target,
        Err(problem) => return Outcome::plain(Err(problem)),
    };
    Outcome::plain(
        engine
            .context(&target.profile.0)
            .ok_or_else(|| not_found("context"))
            .and_then(|c| f(c, target.page)),
    )
}

fn target_page(
    engine: &mut Engine,
    params: Value,
    f: impl FnOnce(&PageInfo) -> Result<Value, lb_api::ErrorObject>,
) -> Outcome {
    let profile = params["profile"].as_str().unwrap_or_default().to_string();
    let page = params
        .get("page")
        .and_then(Value::as_str)
        .map(str::to_string);
    Outcome::plain(
        engine
            .context(&profile)
            .ok_or_else(|| not_found("context"))
            .and_then(|c| {
                let found = c
                    .pages
                    .iter()
                    .find(|p| page.as_ref().map_or(p.active, |id| p.id.0 == *id));
                found.ok_or_else(|| not_found("page")).and_then(f)
            }),
    )
}

fn open(engine: &mut Engine, params: Value) -> Outcome {
    let p: PageOpenParams = match parse(params) {
        Ok(p) => p,
        Err(problem) => return Outcome::plain(Err(problem)),
    };
    let Some(context) = engine.context(&p.profile.0) else {
        return Outcome::plain(Err(not_found("context")));
    };
    let url = p.url.as_deref().unwrap_or("about:blank");
    let page = add_page(context, url, p.background);
    let created = json!({"profile": p.profile.0, "page": page});
    let loaded = json!({"profile": p.profile.0, "page": page.id, "url": page.url});
    let mut events = vec![
        ("page.created".into(), created),
        ("page.loaded".into(), loaded),
    ];
    if context.network_log {
        events.extend(document_requests(&p.profile.0, &page.id.0, &page.url));
    }
    Outcome {
        result: Ok(value(&page)),
        events,
    }
}

fn navigate(engine: &mut Engine, params: Value) -> Outcome {
    let p: NavigateParams = match parse(params) {
        Ok(p) => p,
        Err(problem) => return Outcome::plain(Err(problem)),
    };
    let target = PageTarget {
        profile: p.profile.clone(),
        page: p.page.clone(),
    };
    let Some(context) = engine.context(&target.profile.0) else {
        return Outcome::plain(Err(not_found("context")));
    };
    let Some(page) = context
        .pages
        .iter_mut()
        .find(|pg| target.page.as_ref().map_or(pg.active, |id| pg.id == *id))
    else {
        return Outcome::plain(Err(not_found("page")));
    };
    if p.url == CRASH_ADDRESS {
        return crash(&p.profile.0, page);
    }
    page.url = p.url.clone();
    page.title = title(&p.url);
    context.view = PageView::default();
    let event = json!({"profile": p.profile.0, "page": page.id, "url": page.url});
    let requests = document_requests(&p.profile.0, &page.id.0, &page.url);
    let result = value(NavigationResult {
        page: page.clone(),
        status: Some(200),
    });
    let mut events = vec![
        ("page.navigated".into(), event.clone()),
        ("page.loaded".into(), event),
    ];
    if context.network_log {
        events.extend(requests);
    }
    Outcome {
        result: Ok(result),
        events,
    }
}

/// Chrome's own address that ends the process of the page it is opened in.
const CRASH_ADDRESS: &str = "chrome://crash";

/// A page whose process crashed: it stays open and the navigation fails.
fn crash(profile: &str, page: &PageInfo) -> Outcome {
    let event = json!({"pid": std::process::id() + 1, "kind": "renderer", "exit_code": -1_073_741_819,
                       "profile": profile, "pages": [page.id]});
    Outcome {
        result: Err(ErrorObject::new(
            ErrorKind::NavigationFailed,
            "the page crashed",
        )),
        events: vec![("host.child_crashed".into(), event)],
    }
}
