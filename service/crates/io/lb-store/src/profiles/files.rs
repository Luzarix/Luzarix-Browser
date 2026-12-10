//! Reading and writing the files of a profile folder.

use lb_profile_schema::state::{Counters, StateFormat};
use lb_profile_schema::{Profile, ProfileId, ProfileState};
use serde::Serialize;
use serde::de::DeserializeOwned;

use super::index::{ProfileIndex, ProfileRow};
use crate::atomic_write::{read_with_fallback, write_atomic};
use crate::error::{StoreError, StoreResult};
use crate::layout::StoreLayout;
use crate::migrations::check_format;

fn read_document<T: DeserializeOwned>(path: &std::path::Path, what: &str) -> StoreResult<T> {
    let bytes = read_with_fallback(path).map_err(|error| match error.kind() {
        std::io::ErrorKind::NotFound => StoreError::NotFound(what.to_string()),
        _ => StoreError::Io(error),
    })?;
    let value: serde_json::Value = serde_json::from_slice(&bytes)
        .map_err(|error| StoreError::Format(format!("{what}: {error}")))?;
    check_format(&value, what)?;
    serde_json::from_value(value).map_err(|error| StoreError::Format(format!("{what}: {error}")))
}

fn write_document(path: &std::path::Path, value: &impl Serialize) -> StoreResult<()> {
    let mut bytes =
        serde_json::to_vec_pretty(value).map_err(|error| StoreError::Format(error.to_string()))?;
    bytes.push(b'\n');
    Ok(write_atomic(path, &bytes)?)
}

pub(super) fn read_profile(layout: &StoreLayout, id: &ProfileId) -> StoreResult<Profile> {
    read_document(&layout.profile_file(id), &format!("profile {}", id.0))
}

/// Moves a prepared profile folder to `profiles/<id>`; an existing folder is set aside first and removed after.
pub(super) fn move_in(
    layout: &StoreLayout,
    staged: &std::path::Path,
    id: &ProfileId,
    replace: bool,
) -> StoreResult<()> {
    let target = layout.profile(id);
    std::fs::create_dir_all(layout.profiles())?;
    if !replace {
        return Ok(std::fs::rename(staged, &target)?);
    }
    let aside = target.with_file_name(format!("{}.replaced", id.0));
    let _ = std::fs::remove_dir_all(&aside);
    std::fs::rename(&target, &aside)?;
    if let Err(error) = std::fs::rename(staged, &target) {
        let _ = std::fs::rename(&aside, &target);
        return Err(error.into());
    }
    let _ = std::fs::remove_dir_all(&aside);
    Ok(())
}

/// The profile of a folder that is not in the store yet.
pub(super) fn read_staged(folder: &std::path::Path) -> StoreResult<Profile> {
    read_document(&folder.join("profile.json"), "profile.json of the import")
}

pub(super) fn read_state(layout: &StoreLayout, id: &ProfileId) -> StoreResult<ProfileState> {
    read_document(&layout.state_file(id), &format!("state of {}", id.0))
}

pub(super) fn write_profile(layout: &StoreLayout, profile: &Profile) -> StoreResult<()> {
    write_document(&layout.profile_file(&profile.id), profile)
}

pub(super) fn write_state(layout: &StoreLayout, state: &ProfileState) -> StoreResult<()> {
    write_document(&layout.state_file(&state.profile_id), state)
}

pub(super) fn initial_state(id: ProfileId) -> ProfileState {
    ProfileState {
        schema: StateFormat::LbpState1,
        profile_id: id,
        revision: 0,
        resolved: Default::default(),
        highest_engine: None,
        counters: Counters::default(),
        transferred: None,
    }
}

pub(super) fn remove_profile(layout: &StoreLayout, id: &ProfileId) -> StoreResult<()> {
    let folder = layout.profile(id);
    let removed = folder.with_file_name(format!("{}.removing", id.0));
    std::fs::rename(&folder, &removed)?;
    std::fs::remove_dir_all(removed)?;
    // The engine host's own folder of the profile's runs goes too; it holds nothing of the profile.
    let host = layout.host_data(id);
    if host.exists() {
        std::fs::remove_dir_all(host)?;
    }
    Ok(())
}

/// Builds the index from every `profiles/<id>/profile.json`; returns the problems of unreadable folders.
pub(super) fn scan(layout: &StoreLayout) -> StoreResult<(ProfileIndex, Vec<String>)> {
    let mut index = ProfileIndex::default();
    let mut problems = Vec::new();
    let folder = layout.profiles();
    if !folder.exists() {
        return Ok((index, problems));
    }
    for entry in std::fs::read_dir(folder)? {
        let name = entry?.file_name().to_string_lossy().into_owned();
        let Ok(uuid) = name.parse() else { continue };
        match read_profile(layout, &ProfileId(uuid)) {
            Ok(profile) => index.insert(ProfileRow::of(&profile)),
            Err(error) => problems.push(format!("{name}: {error}")),
        }
    }
    Ok((index, problems))
}
