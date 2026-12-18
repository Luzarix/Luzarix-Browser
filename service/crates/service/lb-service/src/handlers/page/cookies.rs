//! `cookies.import` and `cookies.export` of a running profile: the service reads and writes the text (JSON or
//! Netscape, `lb_formats::cookie_text`) and moves the cookies with the engine's `cookies.set` / `cookies.get`.

use std::path::Path;
use std::sync::Arc;

use lb_api::ErrorKind;
use lb_api::common::delivery::{BlobResult, Delivery};
use lb_api::common::selectors::ProfileSelector;
use lb_api::methods::cookies::export::{CookiesExport, CookiesExportParams};
use lb_api::methods::cookies::get::{CookiesGet, CookiesGetParams};
use lb_api::methods::cookies::import::{CookiesImport, CookiesImportParams};
use lb_api::methods::cookies::set::{CookiesSet, CookiesSetParams};
use lb_api::methods::storage::clear::Count;
use lb_formats::cookie_text::{parse, write};
use lb_server::MethodTable;

use super::forward::call;
use crate::errors::{ApiResult, error};
use crate::service::Service;

/// Cookies per `cookies.set` call, well under the message limit.
const BATCH: usize = 500;

pub(super) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let importer = service.clone();
    table.register::<CookiesImport, _, _>(move |_context, params| {
        let service = importer.clone();
        async move { import(&service, params).await }
    });
    let exporter = service.clone();
    table.register::<CookiesExport, _, _>(move |_context, params| {
        let service = exporter.clone();
        async move { export(&service, params).await }
    });
}

async fn import(service: &Service, params: CookiesImportParams) -> ApiResult<Count> {
    let parsed = parse(&params.text, params.format).map_err(|reason| {
        error(
            ErrorKind::InvalidParams,
            format!("the text is not cookie JSON: {reason}"),
        )
    })?;
    if let Some(first) = parsed.skipped.first() {
        tracing::info!(skipped = parsed.skipped.len(), entry = first.entry, reason = %first.reason,
            "cookie entries left out");
    }
    if parsed.cookies.is_empty() {
        let why = parsed.skipped.first().map_or_else(String::new, |s| {
            format!(" (entry {}: {})", s.entry, s.reason)
        });
        return Err(error(
            ErrorKind::InvalidParams,
            format!("the text has no cookies{why}"),
        ));
    }
    let mut count = 0;
    for chunk in parsed.cookies.chunks(BATCH) {
        let set = CookiesSetParams {
            profile: params.profile.clone(),
            cookies: chunk.to_vec(),
        };
        count += call::<CookiesSet>(service, &set).await?.count;
    }
    Ok(Count { count })
}

async fn export(service: &Service, params: CookiesExportParams) -> ApiResult<BlobResult> {
    let all = CookiesGetParams {
        profile: ProfileSelector(params.profile.0.clone()),
        urls: Vec::new(),
        domain: None,
    };
    let cookies = call::<CookiesGet>(service, &all).await?.cookies;
    let text = write(&cookies, params.format);
    let size_bytes = text.len() as u64;
    match params.to {
        Delivery::Inline => Ok(BlobResult {
            size_bytes,
            data: Some(text),
            path: None,
        }),
        Delivery::File(path) => {
            if !Path::new(&path.0).is_absolute() {
                return Err(error(
                    ErrorKind::InvalidParams,
                    "the file path must be absolute",
                ));
            }
            let target = path.0.clone();
            tokio::task::spawn_blocking(move || std::fs::write(&target, text))
                .await
                .map_err(|e| error(ErrorKind::InternalError, e.to_string()))?
                .map_err(|e| {
                    error(
                        ErrorKind::InvalidParams,
                        format!("cannot write {}: {e}", path.0),
                    )
                })?;
            Ok(BlobResult {
                size_bytes,
                data: None,
                path: Some(path),
            })
        }
    }
}
