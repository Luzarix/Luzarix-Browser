//! Changes to the extensions of a running profile, done by its engine at once.

use std::path::{Path, PathBuf};

use lb_api::methods::extensions::list::ExtensionInfo;
use lb_control::contexts::ContextTarget;
use lb_control::extensions::{
    EngineExtensionsInstall, EngineExtensionsList, EngineExtensionsRemove, EngineExtensionsUpdate,
    ExtensionSwitchParams, ExtensionTarget, InstalledExtension, PackageInstallParams,
};
use lb_engine_link::EngineLink;
use lb_extensions::Package;
use lb_extensions::installed::icon_in;
use lb_extensions::manifest::older;
use lb_extensions::pending::{discard, id_in, lay};
use lb_profile_schema::ProfileId;
use lb_profile_schema::start::ExtensionId;

use super::closed::{later_version, missing};
use super::{blocking, room_for, switch};
use crate::default_extension;
use crate::errors::ApiResult;
use crate::service::Service;

/// An extension as the engine tells it, with the icon from its files. Files outside the profile (loaded by the user
/// from a folder of the computer) are not read.
async fn info(user_data: &Path, one: InstalledExtension) -> ApiResult<ExtensionInfo> {
    let folder = PathBuf::from(&one.folder.0);
    let inside = folder.starts_with(user_data);
    let icon = blocking(move || Ok(inside.then(|| icon_in(&folder)).flatten())).await?;
    Ok(ExtensionInfo {
        in_every_chrome: default_extension::is_default(&one.id),
        id: one.id,
        name: one.name,
        version: one.version,
        enabled: one.enabled,
        pinned: one.pinned,
        icon,
    })
}

async fn installed(link: &EngineLink, id: &ProfileId) -> ApiResult<Vec<InstalledExtension>> {
    let target = ContextTarget { profile: *id };
    Ok(link.call::<EngineExtensionsList>(&target).await?.extensions)
}

/// The extensions of the profile, by name.
pub(crate) async fn list(
    service: &Service,
    id: &ProfileId,
    link: &EngineLink,
) -> ApiResult<Vec<ExtensionInfo>> {
    let user_data = service.layout.user_data(id);
    let mut all = Vec::new();
    for one in installed(link, id).await? {
        all.push(info(&user_data, one).await?);
    }
    all.sort_by(|a, b| (&a.name, &a.id).cmp(&(&b.name, &b.id)));
    Ok(all)
}

/// Installs `package` now.
pub(crate) async fn install(
    service: &Service,
    id: &ProfileId,
    link: &EngineLink,
    package: Package,
    (enable, pin): (bool, Option<bool>),
) -> ApiResult<ExtensionInfo> {
    let extension = id_in(id, &package);
    if enable {
        room_for(service, id, &extension)?;
    }
    let before = installed(link, id).await?;
    let have = before.into_iter().find(|one| one.id == extension);
    if let Some(have) = have.filter(|have| older(&package.version, &have.version)) {
        return Err(later_version(&package.version, &have.version));
    }
    let user_data = service.layout.user_data(id);
    let (folder, profile) = (user_data.clone(), *id);
    let laid = blocking(move || lay(&folder, &profile, &package)).await?;
    let left = PathBuf::from(&laid.folder.0);
    let params = PackageInstallParams {
        profile: *id,
        package: laid,
        enable,
        pin,
    };
    let answer = link.call::<EngineExtensionsInstall>(&params).await;
    // The engine moves the folder away; after a refusal it is still there.
    blocking(move || discard(&left)).await?;
    let one = answer?;
    switch(service, id, &one.id, one.enabled)?;
    info(&user_data, one).await
}

/// Switches or pins an extension.
pub(crate) async fn update(
    service: &Service,
    id: &ProfileId,
    link: &EngineLink,
    extension: &ExtensionId,
    (enabled, pinned): (Option<bool>, Option<bool>),
) -> ApiResult<ExtensionInfo> {
    if enabled == Some(true) {
        room_for(service, id, extension)?;
    }
    let params = ExtensionSwitchParams {
        profile: *id,
        extension: extension.clone(),
        enabled,
        pinned,
    };
    let one = link.call::<EngineExtensionsUpdate>(&params).await?;
    switch(service, id, &one.id, one.enabled)?;
    info(&service.layout.user_data(id), one).await
}

/// Removes an extension.
pub(crate) async fn remove(
    service: &Service,
    id: &ProfileId,
    link: &EngineLink,
    extension: &ExtensionId,
) -> ApiResult<()> {
    let all = installed(link, id).await?;
    if !all.iter().any(|one| one.id == *extension) {
        return Err(missing(extension));
    }
    let params = ExtensionTarget {
        profile: *id,
        extension: extension.clone(),
    };
    link.call::<EngineExtensionsRemove>(&params).await?;
    switch(service, id, extension, false)
}
