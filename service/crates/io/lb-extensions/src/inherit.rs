//! A cloned profile without the data of its source gets the source's extensions as packages waiting for its first
//! start.

use std::path::Path;

use lb_api::methods::extensions::library::PackageId;
use lb_profile_schema::ProfileId;
use lb_profile_schema::start::ExtensionId;

use crate::error::ExtensionResult;
use crate::identity::own_key;
use crate::installed::{self, Installed};
use crate::library::Package;
use crate::manifest;
use crate::pending::{Pending, lay};

/// A profile: its id and its `user-data` folder.
pub type Side<'a> = (&'a ProfileId, &'a Path);

/// Lays the extensions of `source` into `target`; gives the id each one has there. An id made for the source is made
/// again for the target: the two profiles must not share it.
pub fn inherit(
    source: Side<'_>,
    target: Side<'_>,
) -> ExtensionResult<Vec<(ExtensionId, ExtensionId)>> {
    let mut pending = Pending::of(target.1);
    let mut ids = Vec::new();
    for one in installed::read(source.1) {
        let Some(package) = package_of(&one, source.0) else {
            continue;
        };
        let laid = lay(target.1, target.0, &package)?;
        pending.install(&laid, &package);
        if one.pinned {
            pending.pin(&laid.id, true);
        }
        ids.push((one.id, laid.id));
    }
    pending.save()?;
    Ok(ids)
}

/// An installed extension as a package; None when its files are not in the profile or not readable.
fn package_of(one: &Installed, owner: &ProfileId) -> Option<Package> {
    let files = one.folder.clone()?;
    let manifest = manifest::read(&files).ok()?;
    let own = own_key(owner, &manifest.name);
    Some(Package {
        id: PackageId(String::new()),
        name: manifest.name,
        version: manifest.version,
        key: manifest.key.filter(|key| *key != own),
        from_store: one.from_store,
        size_bytes: 0,
        files,
    })
}
