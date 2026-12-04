//! `profiles.import_preview`: opens and checks a transfer file without importing it.

use std::path::Path;
use std::sync::Arc;

use lb_api::ErrorKind;
use lb_api::methods::profiles::import_preview::{
    ImportPreview, ImportPreviewParams, ImportWarning, PreviewProfile, ProfilesImportPreview,
    Sender,
};
use lb_diag::Secret;
use lb_profile_schema::ProfileId;
use lb_profile_schema::start::ExtensionId;
use lb_profile_schema::validation::MessageKey;
use lb_server::{CallContext, MethodTable};
use lb_transfer::identity::{code_for_signer, fingerprint};
use lb_transfer::import::{Opened, preview};

use crate::errors::{ApiResult, error};
use crate::service::Service;
use crate::transfer::{contacts, from_transfer, identity};

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<ProfilesImportPreview, _, _>(move |context, params| {
        let service = service.clone();
        async move { handle(&service, &context, params).await }
    });
}

fn warning(profile: Option<ProfileId>, key: &str, args: &[(&str, String)]) -> ImportWarning {
    let args = args
        .iter()
        .map(|(k, v)| ((*k).to_string(), v.clone()))
        .collect();
    ImportWarning {
        profile,
        message_key: MessageKey(key.to_string()),
        args,
    }
}

fn sender(service: &Service, opened: &Opened) -> Sender {
    let code = code_for_signer(&opened.signer).unwrap_or_default();
    let contact = contacts::find(service, &code);
    Sender {
        name: opened.manifest.sender.name.clone(),
        key_fingerprint: fingerprint(&opened.signer),
        known: contact.is_some(),
        trusted: contact.is_some_and(|c| c.trusted),
    }
}

async fn handle(
    service: &Arc<Service>,
    context: &CallContext,
    params: ImportPreviewParams,
) -> ApiResult<ImportPreview> {
    let _ = context;
    let key = identity(service)?;
    let password = params.password.map(Secret::new);
    let path = params.path.0.clone();
    let (opened, profiles) =
        tokio::task::spawn_blocking(move || preview(Path::new(&path), &key, password.as_ref()))
            .await
            .map_err(|e| error(ErrorKind::InternalError, e.to_string()))?
            .map_err(from_transfer)?;
    let sender = sender(service, &opened);
    let mut warnings = Vec::new();
    if !sender.known {
        warnings.push(warning(
            None,
            "import.unknown_sender",
            &[("fingerprint", sender.key_fingerprint.clone())],
        ));
    }
    let listed = opened
        .manifest
        .profiles
        .iter()
        .zip(profiles)
        .map(|(entry, profile)| listed(service, entry, profile, &mut warnings))
        .collect();
    Ok(ImportPreview {
        sender,
        created_at: opened.manifest.created_at,
        mode: opened.manifest.mode,
        min_engine: opened.manifest.min_engine.clone(),
        profiles: listed,
        warnings,
    })
}

fn listed(
    service: &Service,
    entry: &lb_formats::transfer_manifest::ManifestProfile,
    profile: lb_transfer::import::PreviewProfile,
    warnings: &mut Vec<ImportWarning>,
) -> PreviewProfile {
    let existing = service
        .profiles
        .get(&entry.id)
        .ok()
        .map(|(here, _)| here.revision);
    if existing.is_some_and(|here| here >= entry.revision) {
        warnings.push(warning(
            Some(entry.id),
            "import.existing_not_older",
            &[("revision", entry.revision.to_string())],
        ));
    }
    if !profile.extensions.is_empty() {
        warnings.push(warning(
            Some(entry.id),
            "import.extensions_need_confirmation",
            &[("count", profile.extensions.len().to_string())],
        ));
    }
    PreviewProfile {
        id: entry.id,
        name: entry.name.clone(),
        revision: entry.revision,
        existing_revision: existing,
        os: profile.profile.device.os.name,
        parts: profile.parts,
        sites: profile.sites,
        extensions: profile.extensions.into_iter().map(ExtensionId).collect(),
    }
}
