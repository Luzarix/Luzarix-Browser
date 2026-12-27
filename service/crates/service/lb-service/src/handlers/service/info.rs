//! `service.info`.

use std::sync::Arc;

use lb_api::methods::service::info::ServiceInfo;
use lb_api::methods::service::info::{ConnectedClient, ServiceStatus};
use lb_api::session::ClientName;
use lb_platform::capabilities::{HostCapabilities, HostOs};
use lb_profile_schema::EngineVersion;
use lb_profile_schema::device::os::{CpuArch, OsName};
use lb_server::{CallContext, MethodTable};

use crate::errors::ApiResult;
use crate::service::Service;

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<ServiceInfo, _, _>(move |context, params| {
        let service = service.clone();
        async move { handle(&service, &context, params) }
    });
}

fn handle(
    service: &Service,
    context: &CallContext,
    params: lb_rpc::Empty,
) -> ApiResult<ServiceStatus> {
    let _ = (context, params);
    let host = HostCapabilities::detect();
    let running = service.running_count();
    Ok(ServiceStatus {
        version: crate::service::SERVICE_VERSION.to_string(),
        api_versions: lb_server::session::VERSIONS
            .iter()
            .map(|v| v.to_string())
            .collect(),
        os: if host.os == HostOs::Windows {
            OsName::Windows
        } else {
            OsName::Macos
        },
        arch: if host.arch == "aarch64" {
            CpuArch::Arm64
        } else {
            CpuArch::X86_64
        },
        data_dir: service.layout.root().to_string_lossy().into_owned(),
        profiles: service.profiles.len() as u64,
        running,
        engines: installed_versions(service),
        clients: service
            .registry
            .clients()
            .into_iter()
            .map(|(name, since)| ConnectedClient {
                name: ClientName(name),
                since,
            })
            .collect(),
        remote_access: service.settings().remote_access.enabled,
        widevine: crate::widevine::version(service),
        translation_models: crate::translation_models::status(service),
    })
}

/// The installed Chromium versions, each once however many builds of it there are.
fn installed_versions(service: &Service) -> Vec<EngineVersion> {
    let installs = service.runtime.engines.installs();
    let mut versions: Vec<EngineVersion> = installs.into_iter().map(|i| i.version).collect();
    versions.dedup();
    versions
}
