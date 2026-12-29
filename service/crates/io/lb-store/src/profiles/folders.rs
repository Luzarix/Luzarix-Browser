//! The folders the profiles name, from the index.

use std::collections::BTreeMap;

use lb_profile_schema::ProfileId;

use super::index::{ProfileIndex, ProfileRow};
use crate::folders::key;

/// Whether a row is in the folder with this key.
pub(super) fn is_in(row: &ProfileRow, wanted: &str) -> bool {
    row.folder
        .as_deref()
        .is_some_and(|folder| key(folder) == wanted)
}

impl ProfileIndex {
    /// Every folder a profile names, by its key: a spelling of it (the first by order) and how many profiles are in it.
    pub fn folder_counts(&self) -> BTreeMap<String, (String, u64)> {
        let mut counts: BTreeMap<String, (String, u64)> = BTreeMap::new();
        for folder in self.rows.values().filter_map(|row| row.folder.as_ref()) {
            let (name, count) = counts
                .entry(key(folder))
                .or_insert_with(|| (folder.clone(), 0));
            *count += 1;
            if folder < name {
                name.clone_from(folder);
            }
        }
        counts
    }

    /// Profiles in a folder, however they spell it.
    pub fn in_folder(&self, folder: &str) -> Vec<ProfileId> {
        let wanted = key(folder);
        self.rows
            .values()
            .filter(|row| is_in(row, &wanted))
            .map(|row| row.id)
            .collect()
    }
}
