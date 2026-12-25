//! Changes to the extensions of a profile that does not run: noted in its data folder, done by the engine at the next
//! start before any page opens.

use std::path::{Path, PathBuf};

use lb_api::ErrorKind;
use lb_api::methods::extensions::list::ExtensionInfo;
use lb_extensions::installed::{self, Installed};
use lb_extensions::manifest::older;
use lb_extensions::pending::{Pending, discard, lay};
use lb_extensions::{ExtensionError, Package};
use lb_profile_schema::ProfileId;
use lb_profile_schema::start::ExtensionId;

use super::{announce, blocking, enabled, room_for, switch};
use crate::default_extension;
use crate::errors::{ApiResult, error};
use crate::service::Service;

fn info(one: Installed, on: &[ExtensionId]) -> ExtensionInfo {
    ExtensionInfo {
        enabled: on.contains(&one.id),
        in_every_chrome: default_extension::is_default(&one.id),
        id: one.id,
        name: one.name,
        version: one.version,
        pinned: one.pinned,
        icon: one.icon,
    }
}

/// The extensions the next start will have.
pub(crate) async fn list(
    service: &Service,
    id: &ProfileId,
    user_data: PathBuf,
) -> ApiResult<Vec<ExtensionInfo>> {
    let on = enabled(service, id)?;
    let all = blocking(move || Ok(installed::read(&user_data))).await?;
    Ok(all.into_iter().map(|one| info(one, &on)).collect())
}

async fn find(
    service: &Service,
    id: &ProfileId,
    user_data: &Path,
    extension: &ExtensionId,
) -> ApiResult<ExtensionInfo> {
    let all = list(service, id, user_data.to_path_buf()).await?;
    all.into_iter()
        .find(|one| one.id == *extension)
        .ok_or_else(|| missing(extension))
}

/// `not_found` for an extension the profile does not have.
pub(crate) fn missing(extension: &ExtensionId) -> lb_api::ErrorObject {
    let text = format!("the profile has no extension {}", extension.0);
    error(ErrorKind::NotFound, text)
}

/// Lays a package down for the next start; the error is the version the profile has when that is a later one.
fn stage(
    user_data: &Path,
    profile: &ProfileId,
    package: &Package,
    pin: Option<bool>,
) -> Result<Result<ExtensionId, String>, ExtensionError> {
    let before = installed::read(user_data);
    let mut pending = Pending::of(user_data);
    let laid_id = lb_extensions::pending::id_in(profile, package);
    let have = before.into_iter().find(|one| one.id == laid_id);
    if let Some(have) = have.filter(|have| older(&package.version, &have.version)) {
        return Ok(Err(have.version));
    }
    let laid = lay(user_data, profile, package)?;
    pending.install(&laid, package);
    if let Some(pin) = pin {
        pending.pin(&laid.id, pin);
    }
    pending.save().inspect_err(|_| {
        let _ = discard(&pending.files(&laid.id));
    })?;
    Ok(Ok(laid.id))
}

/// Installs `package` at the next start.
pub(crate) async fn install(
    service: &Service,
    id: &ProfileId,
    user_data: PathBuf,
    package: Package,
    (enable, pin): (bool, Option<bool>),
) -> ApiResult<ExtensionInfo> {
    let _one = service.extension_work.lock().await;
    if enable {
        room_for(service, id, &lb_extensions::pending::id_in(id, &package))?;
    }
    let (profile, folder) = (*id, user_data.clone());
    let version = package.version.clone();
    let staged = blocking(move || stage(&folder, &profile, &package, pin)).await?;
    let extension = staged.map_err(|have| later_version(&version, &have))?;
    switch(service, id, &extension, enable)?;
    announce(service, id);
    find(service, id, &user_data, &extension).await
}

/// `conflict` for a package older than what the profile has.
pub(crate) fn later_version(version: &str, have: &str) -> lb_api::ErrorObject {
    let text = format!("the profile has version {have}, later than {version}: remove it first");
    error(ErrorKind::Conflict, text).with_detail(have)
}

/// Switches or pins an extension.
pub(crate) async fn update(
    service: &Service,
    id: &ProfileId,
    user_data: PathBuf,
    extension: &ExtensionId,
    (enable, pin): (Option<bool>, Option<bool>),
) -> ApiResult<ExtensionInfo> {
    let _one = service.extension_work.lock().await;
    find(service, id, &user_data, extension).await?;
    if let Some(pin) = pin {
        let (folder, extension) = (user_data.clone(), extension.clone());
        blocking(move || {
            let mut pending = Pending::of(&folder);
            pending.pin(&extension, pin);
            pending.save()
        })
        .await?;
    }
    if let Some(enable) = enable {
        if enable {
            room_for(service, id, extension)?;
        }
        switch(service, id, extension, enable)?;
    }
    announce(service, id);
    find(service, id, &user_data, extension).await
}

/// Removes an extension.
pub(crate) async fn remove(
    service: &Service,
    id: &ProfileId,
    user_data: PathBuf,
    extension: &ExtensionId,
) -> ApiResult<()> {
    let _one = service.extension_work.lock().await;
    find(service, id, &user_data, extension).await?;
    let wanted = extension.clone();
    blocking(move || {
        let all = installed::read(&user_data);
        let settled = all.iter().any(|one| one.id == wanted && one.settled);
        let mut pending = Pending::of(&user_data);
        pending.remove(&wanted, settled)?;
        pending.save()
    })
    .await?;
    switch(service, id, extension, false)?;
    announce(service, id);
    Ok(())
}
