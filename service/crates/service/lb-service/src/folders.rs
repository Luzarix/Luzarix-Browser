//! The folders of the profiles. A profile carries the name of its folder; every folder somebody made or a profile was
//! put in stays in the list when it is empty ([`lb_store::folders`]). A change of a folder is one of all its profiles.

use std::collections::BTreeMap;

use lb_api::events::folder::FoldersChanged;
use lb_api::events::profile::ProfileUpdated;
use lb_api::methods::folders::info::FolderInfo;
use lb_profile_schema::ProfileId;
use lb_profile_schema::profile::FolderName;
use lb_server::CallContext;
use lb_store::folders::{FolderRecord, key};

use crate::convert::summary_of;
use crate::errors::{ApiResult, from_store, invalid};
use crate::ownership;
use crate::service::Service;

/// Longest name, characters (the pattern of `FolderName`).
const LONGEST: usize = 128;

/// Every folder, ordered by name.
pub(crate) fn infos(service: &Service) -> Vec<FolderInfo> {
    let counts = service.profiles.folder_counts();
    let mut folders: BTreeMap<String, FolderInfo> = counts
        .into_iter()
        .map(|(key, (name, profiles))| (key, info(FolderRecord::named(&name), profiles)))
        .collect();
    for record in service.folders.all() {
        let key = key(&record.name);
        let profiles = folders.get(&key).map_or(0, |folder| folder.profiles);
        folders.insert(key, info(record, profiles));
    }
    folders.into_values().collect()
}

fn info(record: FolderRecord, profiles: u64) -> FolderInfo {
    FolderInfo {
        name: FolderName(record.name),
        color: record.color,
        profiles,
    }
}

/// A stored folder for the API.
pub(crate) fn info_of(service: &Service, record: FolderRecord) -> FolderInfo {
    let profiles = service.profiles.in_folder(&record.name).len() as u64;
    info(record, profiles)
}

/// Keeps the folders the profiles name (at the start of the service); a problem for the log.
pub(crate) fn keep_named(service: &Service) -> Option<String> {
    let counts = service.profiles.folder_counts();
    let names = counts.values().map(|(name, _)| name.as_str());
    let kept = service.folders.keep(names);
    kept.err()
        .map(|problem| format!("the folders of the profiles were not kept: {problem}"))
}

/// A name as it is stored: without spaces at its ends, 1-128 characters on one line.
pub(crate) fn checked(member: &str, name: &FolderName) -> ApiResult<FolderName> {
    let name = name.0.trim();
    if name.is_empty() || name.chars().count() > LONGEST || name.contains(['\r', '\n', '\t']) {
        let rule = "a folder's name has 1 to 128 characters on one line";
        return Err(invalid(member, rule));
    }
    Ok(FolderName(name.to_string()))
}

/// The folder a profile is put in, spelled as the one that is there; an empty name is no folder.
pub(crate) fn settled(
    service: &Service,
    folder: Option<FolderName>,
) -> ApiResult<Option<FolderName>> {
    let Some(folder) = folder.filter(|folder| !folder.0.trim().is_empty()) else {
        return Ok(None);
    };
    let name = checked("meta.folder", &folder)?;
    let known = service.folders.find(&name.0);
    Ok(Some(known.map_or(name, |record| FolderName(record.name))))
}

/// Keeps the folder a profile was put in, and tells the clients when it is a new one.
pub(crate) fn keep(service: &Service, folder: Option<&FolderName>, client: &str) {
    let Some(folder) = folder else {
        return;
    };
    match service.folders.keep([folder.0.as_str()]) {
        Ok(true) => announce(service, client),
        Ok(false) => {}
        // The profile names it: it is there as long as a profile is in it.
        Err(problem) => tracing::warn!(%problem, "a folder was not kept"),
    }
}

/// Tells every client that the list of folders is another one now, after a call of `client`.
pub(crate) fn announce(service: &Service, client: &str) {
    service.events.publish(&FoldersChanged {
        by: Some(client.to_string()),
    });
}

/// The profiles of a folder, all of which the client may change.
pub(crate) fn allowed(
    service: &Service,
    context: &CallContext,
    folder: &FolderName,
    force: bool,
) -> ApiResult<Vec<ProfileId>> {
    let profiles = service.profiles.in_folder(&folder.0);
    for id in &profiles {
        ownership::check(context, &service.registry.creator(id), force)?;
    }
    Ok(profiles)
}

/// Puts `profiles` in another folder, or in none. When one of them cannot be changed the others are all the same.
pub(crate) fn move_all(
    service: &Service,
    profiles: &[ProfileId],
    folder: Option<&FolderName>,
    client: &str,
) -> ApiResult<()> {
    let mut result = Ok(());
    for id in profiles {
        let change = |profile: &mut lb_profile_schema::Profile| profile.folder = folder.cloned();
        match service.profiles.update(id, None, change) {
            Ok(profile) => service.events.publish(&ProfileUpdated {
                profile: summary_of(service, &profile),
                by: Some(client.to_string()),
            }),
            // Deleted meanwhile.
            Err(lb_store::StoreError::NotFound(_)) => {}
            Err(problem) => result = Err(from_store(problem)),
        }
    }
    result
}
