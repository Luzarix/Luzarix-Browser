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
use lb_transfer::TransferIdentity;
use lb_transfer::identity::{code_for_signer, fingerprint};
use lb_transfer::import::{Opened, preview};

use crate::default_extension;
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

/// The signer as this computer knows it: its own key, a contact, or nobody.
fn sender(service: &Service, own: &TransferIdentity, opened: &Opened) -> Sender {
    let code = code_for_signer(&opened.signer).unwrap_or_default();
    let own = code == own.recipient_code();
    let contact = contacts::find(service, &code);
    Sender {
        name: opened.manifest.sender.name.clone(),
        key_fingerprint: fingerprint(&opened.signer),
        known: own || contact.is_some(),
        trusted: own || contact.is_some_and(|c| c.trusted),
        own,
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
    let (key, opened) = tokio::task::spawn_blocking(move || {
        let opened = preview(Path::new(&path), &key, password.as_ref());
        (key, opened)
    })
    .await
    .map_err(|e| error(ErrorKind::InternalError, e.to_string()))?;
    let (opened, profiles) = opened.map_err(from_transfer)?;
    let sender = sender(service, &key, &opened);
    let mut warnings = Vec::new();
    if !sender.known {
        warnings.push(warning(
            None,
            "import.unknown_sender",
            &[("fingerprint", sender.key_fingerprint.clone())],
        ));
    }
    if super::import::needs_engine(service, &opened.manifest.min_engine) {
        let version = opened.manifest.min_engine.0.clone();
        warnings.push(warning(
            None,
            "import.engine_update",
            &[("version", version)],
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
    network_warnings(service, entry.id, &profile, warnings);
    // The one every Chrome has needs nobody's confirmation: the service puts its own copy there.
    let extensions: Vec<_> = profile
        .extensions
        .into_iter()
        .map(ExtensionId)
        .filter(|id| !default_extension::is_default(id))
        .collect();
    if !extensions.is_empty() {
        warnings.push(warning(
            Some(entry.id),
            "import.extensions_need_confirmation",
            &[("count", extensions.len().to_string())],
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
        extensions,
    }
}

fn exit_country(state: &lb_profile_schema::ProfileState) -> Option<String> {
    state
        .resolved
        .exit
        .as_ref()
        .map(|exit| exit.country.0.clone())
}

/// The proxy left out of the file, or a profile here that exits in another country.
fn network_warnings(
    service: &Service,
    id: ProfileId,
    profile: &lb_transfer::import::PreviewProfile,
    warnings: &mut Vec<ImportWarning>,
) {
    let file_country = exit_country(&profile.state);
    if profile.profile.network.route.proxy().is_some() && !profile.has_proxy {
        let country = file_country.clone().unwrap_or_default();
        warnings.push(warning(
            Some(id),
            "import.proxy_not_included",
            &[("country", country)],
        ));
    }
    let here = service
        .profiles
        .get(&id)
        .ok()
        .and_then(|(_, state)| exit_country(&state));
    if let (Some(file), Some(here)) = (file_country, here)
        && file != here
    {
        warnings.push(warning(
            Some(id),
            "import.proxy_country_differs",
            &[("file", file), ("here", here)],
        ));
    }
}
