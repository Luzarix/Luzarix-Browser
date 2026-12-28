//! Profiles on disk (`profiles/<id>/profile.json`, `state.json`) and their in-memory index.

mod files;
mod folders;
pub mod index;
mod removal;

use std::collections::BTreeMap;
use std::sync::RwLock;

use lb_profile_schema::device::look::{Look, Twins};
use lb_profile_schema::network::ProxyId;
use lb_profile_schema::{Profile, ProfileId, ProfileState};

use crate::error::{StoreError, StoreResult};
use crate::layout::StoreLayout;
use index::{ListPage, ListQuery, ProfileIndex, ProfileRow};

/// The profiles of one data folder.
#[derive(Debug)]
pub struct ProfileStore {
    layout: StoreLayout,
    index: RwLock<ProfileIndex>,
}

impl ProfileStore {
    /// Opens the store and builds the index from the profile files (unreadable folders are skipped and reported).
    pub fn open(layout: StoreLayout) -> StoreResult<(ProfileStore, Vec<String>)> {
        let (index, problems) = files::scan(&layout)?;
        Ok((
            ProfileStore {
                layout,
                index: RwLock::new(index),
            },
            problems,
        ))
    }

    fn index(&self) -> std::sync::RwLockReadGuard<'_, ProfileIndex> {
        self.index
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn index_mut(&self) -> std::sync::RwLockWriteGuard<'_, ProfileIndex> {
        self.index
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Adds a new profile with a fresh state; the name must be free (ignoring case).
    pub fn create(&self, profile: &Profile) -> StoreResult<ProfileState> {
        let mut index = self.index_mut();
        if index.get(&profile.id).is_some() {
            return Err(StoreError::Conflict(format!(
                "profile {} exists",
                profile.id.0
            )));
        }
        if index.find_name(&profile.name.0).is_some() {
            return Err(StoreError::Conflict(format!(
                "the name {} is taken",
                profile.name.0
            )));
        }
        let state = files::initial_state(profile.id);
        files::write_profile(&self.layout, profile)?;
        files::write_state(&self.layout, &state)?;
        index.insert(ProfileRow::of(profile));
        Ok(state)
    }

    /// A profile and its state.
    pub fn get(&self, id: &ProfileId) -> StoreResult<(Profile, ProfileState)> {
        if self.index().get(id).is_none() {
            return Err(StoreError::NotFound(format!("profile {}", id.0)));
        }
        Ok((
            files::read_profile(&self.layout, id)?,
            files::read_state(&self.layout, id)?,
        ))
    }

    /// Finds a profile by id (first) or by exact name, ignoring case.
    pub fn resolve(&self, selector: &str) -> StoreResult<ProfileId> {
        let index = self.index();
        if let Ok(uuid) = selector.parse() {
            let id = ProfileId(uuid);
            if index.get(&id).is_some() {
                return Ok(id);
            }
        }
        index
            .find_name(selector)
            .ok_or_else(|| StoreError::NotFound(format!("profile {selector}")))
    }

    /// Changes a profile; the revision grows by one. With `if_revision`, the stored revision must equal it.
    pub fn update(
        &self,
        id: &ProfileId,
        if_revision: Option<u64>,
        change: impl FnOnce(&mut Profile),
    ) -> StoreResult<Profile> {
        let mut index = self.index_mut();
        let mut profile = files::read_profile(&self.layout, id)?;
        if let Some(expected) = if_revision.filter(|&expected| expected != profile.revision) {
            return Err(StoreError::StaleRevision {
                expected,
                actual: profile.revision,
            });
        }
        change(&mut profile);
        profile.id = *id;
        if index
            .find_name(&profile.name.0)
            .is_some_and(|other| other != *id)
        {
            return Err(StoreError::Conflict(format!(
                "the name {} is taken",
                profile.name.0
            )));
        }
        profile.revision += 1;
        files::write_profile(&self.layout, &profile)?;
        index.insert(ProfileRow::of(&profile));
        Ok(profile)
    }

    /// Writes a profile's state (its revision grows by one).
    pub fn write_state(&self, state: &mut ProfileState) -> StoreResult<()> {
        state.revision += 1;
        files::write_state(&self.layout, state)
    }

    /// Deletes a profile and its folder; a profile whose files somebody holds for longer stays whole. Takes as long
    /// as the folder is big.
    pub fn delete(&self, id: &ProfileId) -> StoreResult<()> {
        if self.index().get(id).is_none() {
            return Err(StoreError::NotFound(format!("profile {}", id.0)));
        }
        removal::remove_profile(&self.layout, id)?;
        self.index_mut().remove(id);
        Ok(())
    }

    /// Moves a prepared profile folder (`profile.json`, `state.json`, `user-data/`) in by renaming it; a profile
    /// with the same id is replaced only with `replace`. The name must be free.
    pub fn adopt(&self, staged: &std::path::Path, replace: bool) -> StoreResult<Profile> {
        let profile = files::read_staged(staged)?;
        let mut index = self.index_mut();
        let exists = index.get(&profile.id).is_some();
        if exists && !replace {
            return Err(StoreError::Conflict(format!(
                "profile {} exists",
                profile.id.0
            )));
        }
        if index
            .find_name(&profile.name.0)
            .is_some_and(|other| other != profile.id)
        {
            return Err(StoreError::Conflict(format!(
                "the name {} is taken",
                profile.name.0
            )));
        }
        files::move_in(&self.layout, staged, &profile.id, exists)?;
        index.insert(ProfileRow::of(&profile));
        Ok(profile)
    }

    /// A page of profiles matching the query, ordered by name.
    pub fn list(&self, query: &ListQuery) -> ListPage {
        self.index().list(query)
    }

    /// Every profile id.
    pub fn ids(&self) -> Vec<ProfileId> {
        self.index().ids()
    }

    /// Every folder a profile names, by its [`crate::folders::key`]: a spelling of it and how many profiles are in it.
    pub fn folder_counts(&self) -> BTreeMap<String, (String, u64)> {
        self.index().folder_counts()
    }

    /// Profiles in a folder, however they spell it.
    pub fn in_folder(&self, folder: &str) -> Vec<ProfileId> {
        self.index().in_folder(folder)
    }

    /// Profiles whose network uses `proxy`.
    pub fn using_proxy(&self, proxy: &ProxyId) -> Vec<ProfileId> {
        self.index().using_proxy(proxy)
    }

    /// The profiles, but `own`, that sites can take for the same computer as one with `look` behind `proxy` (`None`:
    /// this computer's own address).
    pub fn twins(&self, look: &Look, proxy: Option<&ProxyId>, own: Option<&ProfileId>) -> Twins {
        self.index().twins(look, proxy, own)
    }

    /// Number of profiles.
    pub fn len(&self) -> usize {
        self.index().len()
    }

    /// No profiles.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
