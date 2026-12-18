//! `cookies.*`, `storage.clear`, `permissions.set`, `downloads.*`, `dialogs.answer`.

use lb_api::ErrorKind;
use lb_api::methods::cookies::get::CookieList;
use lb_api::methods::cookies::set::CookiesSetParams;
use lb_api::methods::storage::clear::{Count, StorageClearParams, StorageType};
use serde_json::{Value, json};

use super::{parse, value};
use crate::dispatch::{Outcome, not_found, unsupported};
use crate::state::{Context, Engine};

pub(crate) fn call(engine: &mut Engine, method: &str, params: Value) -> Outcome {
    let profile = params["profile"].as_str().unwrap_or_default().to_string();
    let Some(context) = engine.context(&profile) else {
        return Outcome::plain(Err(not_found("context")));
    };
    let result = match method {
        "cookies.get" => Ok(value(CookieList {
            cookies: context.cookies.clone(),
        })),
        "cookies.set" => parse::<CookiesSetParams>(params).map(|p| {
            let count = p.cookies.len() as u64;
            for cookie in p.cookies {
                context.cookies.retain(|c| {
                    !(c.name == cookie.name && c.domain == cookie.domain && c.path == cookie.path)
                });
                context
                    .storage
                    .entry(format!("https://{}", cookie.domain.trim_start_matches('.')))
                    .or_default();
                context.cookies.push(cookie);
            }
            value(Count { count })
        }),
        "cookies.delete" => {
            let before = context.cookies.len();
            let name = params["name"].as_str().map(str::to_string);
            context
                .cookies
                .retain(|c| name.as_ref().is_some_and(|n| *n != c.name));
            Ok(value(Count {
                count: (before - context.cookies.len()) as u64,
            }))
        }
        "storage.clear" => parse::<StorageClearParams>(params).map(|p| clear(context, &p)),
        "permissions.set" | "downloads.set_dir" => Ok(json!({})),
        "downloads.list" => Ok(json!({"downloads": []})),
        "downloads.cancel" => Err(not_found("download")),
        "dialogs.answer" => Err(lb_api::ErrorObject::new(
            ErrorKind::InvalidState,
            "no dialog is open",
        )),
        _ => return unsupported(method),
    };
    Outcome::plain(result)
}

/// `storage.clear`: the kinds go from every origin (cookies with `cookies`); counts the origins.
fn clear(context: &mut Context, params: &StorageClearParams) -> Value {
    let count = context.storage.len() as u64;
    if params.types.contains(&StorageType::Cookies) {
        context.cookies.clear();
    }
    for kinds in context.storage.values_mut() {
        kinds.retain(|k| !params.types.contains(k));
    }
    value(Count { count })
}
