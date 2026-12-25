//! `profiles.export`: stopped profiles → one encrypted, signed `.lbprofile`; `move` marks them as handed over.

use std::path::PathBuf;
use std::sync::Arc;

use lb_api::ErrorKind;
use lb_api::events::profile::ProfileExportProgress;
use lb_api::methods::profiles::export::{
    ExportResult, ProfileExportParams, ProfilesExport, Protection, TransferMode,
};
use lb_diag::Secret;
use lb_formats::transfer_manifest::TransferSender;
use lb_profile_schema::state::Transferred;
use lb_profile_schema::{ProfileId, Timestamp};
use lb_server::{CallContext, MethodTable};
use lb_transfer::crypto::encryption::Protect;
use lb_transfer::export::{ExportOutcome, ExportRequest, export};

use crate::errors::{ApiResult, error, from_store, invalid};
use crate::holds::{Hold, Use};
use crate::service::Service;
use crate::transfer::{contacts, from_transfer, identity, scratch, sources::source};

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<ProfilesExport, _, _>(move |context, params| {
        let service = service.clone();
        async move { handle(&service, &context, params).await }
    });
}

fn now() -> Timestamp {
    Timestamp(
        time::OffsetDateTime::now_utc()
            .replace_nanosecond(0)
            .unwrap_or(time::OffsetDateTime::UNIX_EPOCH),
    )
}

/// Takes the files of the profiles: none of them starts or changes until the file is written and, in a move, the
/// profile is marked as handed over.
fn take(
    service: &Service,
    selectors: &[lb_api::common::selectors::ProfileSelector],
    mode: TransferMode,
) -> ApiResult<Vec<Hold>> {
    let how = match mode {
        TransferMode::Move => Use::Change,
        TransferMode::Copy => Use::Read,
    };
    let mut holds: Vec<Hold> = Vec::new();
    for selector in selectors {
        let id = service.profiles.resolve(&selector.0).map_err(from_store)?;
        if holds.iter().any(|hold| hold.id == id) {
            continue;
        }
        let hold = service.registry.hold(&id, how).map_err(|refusal| {
            refusal.told(format!("profile {} runs: stop it first", selector.0))
        })?;
        if service
            .profiles
            .get(&id)
            .map_err(from_store)?
            .1
            .transferred
            .is_some()
        {
            return Err(error(
                ErrorKind::InvalidState,
                format!("profile {} was handed over; reclaim it first", selector.0),
            ));
        }
        holds.push(hold);
    }
    Ok(holds)
}

fn receiver(service: &Service, protect: &Protection) -> Option<String> {
    match protect {
        Protection::Recipients(codes) if codes.len() == 1 => Some(
            contacts::find(service, &codes[0].0).map_or_else(|| codes[0].0.clone(), |c| c.name),
        ),
        _ => None,
    }
}

fn request_of(service: &Service, params: &ProfileExportParams, to: PathBuf) -> ExportRequest {
    let protect = match &params.protect {
        Protection::Recipients(codes) => {
            Protect::Recipients(codes.iter().map(|c| c.0.clone()).collect())
        }
        Protection::Password(text) => Protect::Password {
            passphrase: Secret::new(text.clone()),
            work_factor: None,
        },
    };
    ExportRequest {
        to,
        include: params.include.clone(),
        protect,
        mode: params.mode,
        exclude_sites: params.exclude_sites.clone(),
        sender: TransferSender {
            name: None,
            service: format!("lbd/{}", crate::service::SERVICE_VERSION),
        },
        scratch: scratch(service, "export"),
    }
}

/// Runs the export off the async threads, with progress events.
async fn run(
    service: &Service,
    request: ExportRequest,
    sources: Vec<lb_transfer::export::ProfileSource>,
    path: lb_api::common::delivery::FilePath,
) -> ApiResult<ExportOutcome> {
    let (key, events) = (identity(service)?, service.events.clone());
    let outcome = tokio::task::spawn_blocking(move || {
        export(&request, &sources, &key, |done, total| {
            if done == total || done % (8 << 20) < (1 << 16) {
                events.publish(&ProfileExportProgress {
                    path: path.clone(),
                    done_bytes: done,
                    total_bytes: Some(total),
                });
            }
        })
    })
    .await
    .map_err(|e| error(ErrorKind::InternalError, e.to_string()))?
    .map_err(from_transfer)?;
    if let Some(first) = outcome.unmapped.first() {
        tracing::warn!(files = outcome.unmapped.len(), %first, "files outside the profile file map were left out");
    }
    Ok(outcome)
}

async fn handle(
    service: &Arc<Service>,
    context: &CallContext,
    params: ProfileExportParams,
) -> ApiResult<ExportResult> {
    let _ = context;
    let to = PathBuf::from(&params.to.0);
    if !to.is_absolute() {
        return Err(invalid("to", "the file path must be absolute"));
    }
    let holds = take(service, &params.profiles, params.mode)?;
    let ids: Vec<ProfileId> = holds.iter().map(|hold| hold.id).collect();
    let sources = ids
        .iter()
        .map(|id| source(service, id, &params.include))
        .collect::<ApiResult<Vec<_>>>()?;
    let request = request_of(service, &params, to);
    let outcome = run(service, request, sources, params.to.clone()).await?;
    if params.mode == TransferMode::Move {
        hand_over(service, &ids, receiver(service, &params.protect))?;
    }
    drop(holds);
    Ok(ExportResult {
        path: params.to,
        size_bytes: outcome.size,
        sha256: outcome.sha256,
        profiles: ids.len() as u32,
    })
}

fn hand_over(service: &Service, ids: &[ProfileId], to: Option<String>) -> ApiResult<()> {
    for id in ids {
        let (_, mut state) = service.profiles.get(id).map_err(from_store)?;
        state.transferred = Some(Transferred {
            at: now(),
            to: to.clone(),
        });
        service
            .profiles
            .write_state(&mut state)
            .map_err(from_store)?;
    }
    Ok(())
}
