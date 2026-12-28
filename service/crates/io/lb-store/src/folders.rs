//! The folders of the profiles (`folders.json`): their names as people wrote them, and their colour marks. A profile
//! names its folder itself; this list keeps the folders that are empty too. Names are compared without case and without
//! spaces at the ends ([`key`]).

use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};

use lb_profile_schema::profile::ProfileColor;
use serde::{Deserialize, Serialize};

use crate::atomic_write::{is_json, previous_of, read_with_fallback, write_atomic};
use crate::error::{StoreError, StoreResult};
use crate::layout::StoreLayout;

/// What two names of one folder have in common.
pub fn key(name: &str) -> String {
    name.trim().to_lowercase()
}

/// A stored folder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FolderRecord {
    /// Its name.
    pub name: String,
    /// Colour mark.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<ProfileColor>,
}

impl FolderRecord {
    /// A folder without a colour.
    pub fn named(name: &str) -> FolderRecord {
        FolderRecord {
            name: name.trim().to_string(),
            color: None,
        }
    }
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct FolderFile {
    format: String,
    folders: Vec<FolderRecord>,
}

const FORMAT: &str = "lb-folders/1";

/// The folders of a data folder.
#[derive(Debug)]
pub struct FolderStore {
    path: PathBuf,
    all: Mutex<Vec<FolderRecord>>,
}

fn read(path: &std::path::Path) -> StoreResult<Vec<FolderRecord>> {
    if !path.exists() && !previous_of(path).exists() {
        return Ok(Vec::new());
    }
    let file: FolderFile = serde_json::from_slice(&read_with_fallback(path, is_json)?)
        .map_err(|error| StoreError::Format(format!("folders.json: {error}")))?;
    if file.format != FORMAT {
        let found = file.format;
        return Err(StoreError::Format(format!("folders.json: format {found}")));
    }
    Ok(file.folders)
}

fn position(all: &[FolderRecord], name: &str) -> Option<usize> {
    let wanted = key(name);
    all.iter().position(|record| key(&record.name) == wanted)
}

fn unknown(name: &str) -> StoreError {
    StoreError::NotFound(format!("folder {}", name.trim()))
}

impl FolderStore {
    /// The folders of `layout`. A file that cannot be read is told and left alone until the first change: the folders
    /// of the profiles are known from the profiles.
    pub fn open(layout: &StoreLayout) -> (FolderStore, Option<String>) {
        let path = layout.folders();
        let (all, problem) = match read(&path) {
            Ok(all) => (all, None),
            Err(problem) => (Vec::new(), Some(problem.to_string())),
        };
        let all = Mutex::new(all);
        (FolderStore { path, all }, problem)
    }

    fn locked(&self) -> MutexGuard<'_, Vec<FolderRecord>> {
        self.all.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Changes the list and stores it; what could not be stored is not changed.
    fn change<T>(
        &self,
        change: impl FnOnce(&mut Vec<FolderRecord>) -> StoreResult<T>,
    ) -> StoreResult<T> {
        let mut all = self.locked();
        let mut folders = all.clone();
        let done = change(&mut folders)?;
        if folders != *all {
            let format = FORMAT.to_string();
            let file = FolderFile { format, folders };
            let bytes = serde_json::to_vec_pretty(&file)
                .map_err(|error| StoreError::Format(error.to_string()))?;
            write_atomic(&self.path, &bytes)?;
            *all = file.folders;
        }
        Ok(done)
    }

    /// Every folder, in the order they were made.
    pub fn all(&self) -> Vec<FolderRecord> {
        self.locked().clone()
    }

    /// The folder `name` means.
    pub fn find(&self, name: &str) -> Option<FolderRecord> {
        let all = self.locked();
        position(&all, name).map(|index| all[index].clone())
    }

    /// Makes the folders of `names` that are not there yet; whether there was one.
    pub fn keep<'a>(&self, names: impl IntoIterator<Item = &'a str>) -> StoreResult<bool> {
        self.change(|all| {
            let before = all.len();
            for name in names {
                if position(all, name).is_none() {
                    all.push(FolderRecord::named(name));
                }
            }
            Ok(all.len() > before)
        })
    }

    /// Makes a folder; its name must be free.
    pub fn create(&self, record: FolderRecord) -> StoreResult<()> {
        self.change(|all| {
            if let Some(index) = position(all, &record.name) {
                let taken = &all[index].name;
                return Err(StoreError::Conflict(format!("the folder {taken} exists")));
            }
            all.push(record);
            Ok(())
        })
    }

    /// Gives a folder another name; no other folder may have it.
    pub fn rename(&self, folder: &str, name: &str) -> StoreResult<FolderRecord> {
        self.change(|all| {
            let index = position(all, folder).ok_or_else(|| unknown(folder))?;
            if let Some(other) = position(all, name).filter(|&other| other != index) {
                let taken = &all[other].name;
                return Err(StoreError::Conflict(format!("the folder {taken} exists")));
            }
            all[index].name = name.trim().to_string();
            Ok(all[index].clone())
        })
    }

    /// Gives a folder a colour mark, or none.
    pub fn set_color(
        &self,
        folder: &str,
        color: Option<ProfileColor>,
    ) -> StoreResult<FolderRecord> {
        self.change(|all| {
            let index = position(all, folder).ok_or_else(|| unknown(folder))?;
            all[index].color = color;
            Ok(all[index].clone())
        })
    }

    /// Removes a folder.
    pub fn remove(&self, folder: &str) -> StoreResult<FolderRecord> {
        self.change(|all| {
            let index = position(all, folder).ok_or_else(|| unknown(folder))?;
            Ok(all.remove(index))
        })
    }
}
