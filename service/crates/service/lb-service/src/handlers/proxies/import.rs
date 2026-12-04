//! `proxies.import`: one proxy per line.

use std::sync::Arc;

use lb_api::methods::proxies::import::ProxiesImport;
use lb_api::methods::proxies::import::{ProxyImportParams, ProxyImportResult, SkippedLine};
use lb_api::methods::proxies::info::ProxyProtocol;
use lb_server::{CallContext, MethodTable};

use crate::proxy_url::parse_line;

use crate::errors::ApiResult;
use crate::service::Service;

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<ProxiesImport, _, _>(move |context, params| {
        let service = service.clone();
        async move { handle(&service, &context, params) }
    });
}

fn handle(
    service: &Service,
    context: &CallContext,
    params: ProxyImportParams,
) -> ApiResult<ProxyImportResult> {
    let _ = context;
    let default = params.default_protocol.unwrap_or(ProxyProtocol::Http);
    let mut result = ProxyImportResult {
        added: Vec::new(),
        skipped: Vec::new(),
    };
    for (index, line) in params.text.lines().enumerate() {
        if line.trim().is_empty() || line.trim_start().starts_with('#') {
            continue;
        }
        match parse_line(line, default) {
            Some(address) => result.added.push(super::add_address(
                service,
                address,
                None,
                params.tags.clone(),
            )?),
            None => result.skipped.push(SkippedLine {
                line: index as u32 + 1,
                reason: "not a proxy".into(),
            }),
        }
    }
    Ok(result)
}
