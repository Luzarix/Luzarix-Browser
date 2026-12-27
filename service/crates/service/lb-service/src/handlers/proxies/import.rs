//! `proxies.import`: one proxy per line; every rejected line is reported with its number and reason (not a proxy,
//! already listed). The list and the passwords are written once, whatever the number of lines.

use std::collections::BTreeSet;
use std::sync::Arc;

use lb_api::methods::proxies::import::ProxiesImport;
use lb_api::methods::proxies::import::{ProxyImportParams, ProxyImportResult, SkippedLine};
use lb_api::methods::proxies::info::{ProxyInfo, ProxyProtocol};
use lb_diag::Secret;
use lb_profile_schema::network::ProxyId;
use lb_server::{CallContext, MethodTable};
use lb_store::proxies::ProxyRecord;

use crate::errors::{ApiResult, from_store};
use crate::proxy_url::{ProxyAddress, parse_line_checked, scheme};
use crate::service::Service;

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<ProxiesImport, _, _>(move |context, params| {
        let service = service.clone();
        async move { handle(&service, &context, params) }
    });
}

/// What makes two proxies the same entry: protocol, host, port and user.
type Identity = (String, String, u16, Option<String>);

fn identity(protocol: &str, host: &str, port: u16, username: Option<&String>) -> Identity {
    (
        protocol.to_string(),
        host.to_ascii_lowercase(),
        port,
        username.cloned(),
    )
}

fn record_of(address: ProxyAddress, tags: &[String]) -> ProxyRecord {
    ProxyRecord {
        id: uuid::Uuid::new_v4(),
        name: None,
        protocol: scheme(address.protocol).to_string(),
        host: address.host,
        port: address.port,
        username: address.username,
        tags: tags.to_vec(),
        rotate_url: None,
        last_check: None,
    }
}

fn info_of(record: &ProxyRecord, protocol: ProxyProtocol, has_password: bool) -> ProxyInfo {
    ProxyInfo {
        id: ProxyId(record.id),
        name: None,
        protocol,
        host: record.host.clone(),
        port: record.port,
        username: record.username.clone(),
        has_password,
        tags: record.tags.clone(),
        rotate_url: None,
        used_by: 0,
        last_check: None,
    }
}

/// The lines read so far.
#[derive(Default)]
struct Batch {
    known: BTreeSet<Identity>,
    records: Vec<ProxyRecord>,
    passwords: Vec<(String, Option<Secret<String>>)>,
    added: Vec<ProxyInfo>,
    skipped: Vec<SkippedLine>,
}

impl Batch {
    /// Takes line `number`: a new proxy, or a skipped line with its reason.
    fn take(&mut self, number: u32, line: &str, default: ProxyProtocol, tags: &[String]) {
        let skip = |reason: String| SkippedLine {
            line: number,
            reason,
        };
        let address = match parse_line_checked(line, default) {
            Ok(address) => address,
            Err(reason) => return self.skipped.push(skip(reason)),
        };
        let key = identity(
            scheme(address.protocol),
            &address.host,
            address.port,
            address.username.as_ref(),
        );
        if !self.known.insert(key) {
            return self.skipped.push(skip("already in the list".into()));
        }
        let (protocol, password) = (address.protocol, address.password.clone());
        let record = record_of(address, tags);
        self.added
            .push(info_of(&record, protocol, password.is_some()));
        self.passwords
            .push((record.id.to_string(), password.map(Secret::new)));
        self.records.push(record);
    }
}

fn handle(
    service: &Service,
    context: &CallContext,
    params: ProxyImportParams,
) -> ApiResult<ProxyImportResult> {
    let default = params.default_protocol.unwrap_or(ProxyProtocol::Http);
    let known = service
        .proxies
        .all()
        .map_err(from_store)?
        .iter()
        .map(|r| identity(&r.protocol, &r.host, r.port, r.username.as_ref()))
        .collect();
    let mut batch = Batch {
        known,
        ..Batch::default()
    };
    for (index, line) in params.text.lines().enumerate() {
        if !line.trim().is_empty() && !line.trim_start().starts_with('#') {
            let number = u32::try_from(index + 1).unwrap_or(u32::MAX);
            batch.take(number, line, default, &params.tags);
        }
    }
    service
        .secrets
        .set_proxy_passwords(&batch.passwords)
        .map_err(from_store)?;
    service
        .proxies
        .put_many(batch.records)
        .map_err(from_store)?;
    if !batch.added.is_empty() {
        super::announce_change(service, &context.client);
    }
    Ok(ProxyImportResult {
        added: batch.added,
        skipped: batch.skipped,
    })
}
