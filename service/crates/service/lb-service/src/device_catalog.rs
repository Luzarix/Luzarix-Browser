//! The device catalogue of this service: the built-in one, and in `<data>/catalog/gpu_sets/` the GPU sets that are not in
//! it — the card of this computer ([`crate::own_gpu`], ADR 0017) and the cards of profiles from other computers. They
//! stay: a profile keeps the set it was made with. `<data>/catalog/this-computer.json` names the one of this computer.

use std::path::{Path, PathBuf};
use std::sync::{Arc, PoisonError, RwLock};

use lb_api::ErrorKind;
use lb_catalog::family::card_of;
use lb_catalog::reading::{major, same_values};
use lb_catalog::records::Origin;
use lb_catalog::records::gpu::GpuSetRecord;
use lb_catalog::{Catalog, CatalogError, CatalogFile, builtin, load};
use lb_profile_schema::{CatalogRef, EngineVersion};
use lb_store::atomic_write::{is_json, read_with_fallback, write_atomic};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::errors::{ApiResult, error, from_store};

/// The computer's own card, and on what it was read: another card or another Chrome may answer differently.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Own {
    /// Its set.
    pub(crate) set: CatalogRef,
    /// The conditions.
    pub(crate) on: Conditions,
}

/// What a reading of the card depends on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Conditions {
    /// The display adapters with their memory (MiB), as the OS names them.
    pub(crate) adapters: Vec<(String, Option<u32>)>,
    /// Chrome's major version.
    pub(crate) chrome: String,
}

/// The catalogue and its folder.
#[derive(Debug)]
pub struct DeviceCatalog {
    folder: PathBuf,
    known: RwLock<Known>,
}

#[derive(Debug, Clone)]
struct Known {
    catalog: Arc<Catalog>,
    on: Option<Conditions>,
}

fn broken(problem: CatalogError) -> lb_api::ErrorObject {
    error(
        ErrorKind::InternalError,
        format!("device catalogue: {problem}"),
    )
}

impl DeviceCatalog {
    /// The built-in catalogue with what `folder` (`StoreLayout::catalog`) adds; files that cannot be used are told and
    /// left out.
    pub fn open(folder: PathBuf) -> ApiResult<(DeviceCatalog, Vec<String>)> {
        let mut catalog = builtin::catalog().map_err(broken)?.clone();
        let mut problems = Vec::new();
        for file in files(&folder.join("gpu_sets")) {
            match sets_of(&file).and_then(|sets| catalog.with_gpu_sets(sets)) {
                Ok(more) => catalog = more,
                Err(problem) => problems.push(format!("{}: {problem}", file.display())),
            }
        }
        let own = read_with_fallback(&own_file(&folder), is_json).ok();
        let own: Option<Own> = own.and_then(|bytes| serde_json::from_slice(&bytes).ok());
        let own = own.filter(|own| catalog.gpu(&own.set).is_some());
        catalog.own = own.as_ref().map(|own| own.set.clone());
        let known = RwLock::new(Known {
            catalog: Arc::new(catalog),
            on: own.map(|own| own.on),
        });
        Ok((DeviceCatalog { folder, known }, problems))
    }

    fn known(&self) -> Known {
        let known = self.known.read().unwrap_or_else(PoisonError::into_inner);
        known.clone()
    }

    /// The catalogue as it is now.
    pub fn current(&self) -> Arc<Catalog> {
        self.known().catalog
    }

    /// On what the computer's own card was read.
    pub(crate) fn read_on(&self) -> Option<Conditions> {
        self.known().on
    }

    /// The set as a page of the engine `version` reads it on this computer, when that differs from its record: the
    /// computer's card was read with that Chrome ([`Catalog::as_read`]).
    pub(crate) fn as_read(
        &self,
        set: &CatalogRef,
        version: &EngineVersion,
    ) -> Option<GpuSetRecord> {
        let known = self.known();
        let read_with = known.on?.chrome;
        let same = major(&version.0) == Some(read_with.as_str());
        same.then(|| known.catalog.as_read(known.catalog.gpu(set)?))?
    }

    /// The record of a set as JSON, for a profile that goes to another computer.
    pub(crate) fn document(&self, set: &CatalogRef) -> Option<Vec<u8>> {
        serde_json::to_vec_pretty(self.current().gpu(set)?).ok()
    }

    /// Keeps the set that came with a profile from another computer, when it is the one the profile names and the
    /// catalogue lacks it.
    pub(crate) fn carry(&self, wanted: &CatalogRef, document: &[u8]) -> Result<(), String> {
        let set: GpuSetRecord = serde_json::from_slice(document).map_err(|e| e.to_string())?;
        if set.reference() != *wanted {
            return Err(format!("the profile does not have the card {}", set.id.0));
        }
        let mut carried = set;
        carried.source.origin = Origin::Carried;
        let mut known = self.known.write().unwrap_or_else(PoisonError::into_inner);
        if known.catalog.gpu(wanted).is_some() {
            return Ok(());
        }
        self.keep(&mut known, &carried).map_err(|e| e.message)
    }

    /// Adds a set to the catalogue; it takes the place of the same one that came with a profile.
    fn keep(&self, known: &mut Known, set: &GpuSetRecord) -> ApiResult<()> {
        let mut catalog = Catalog::clone(&known.catalog);
        let carried = |has: &GpuSetRecord| {
            has.reference() == set.reference() && has.source.origin == Origin::Carried
        };
        catalog.gpu_sets.retain(|has| !carried(has));
        if catalog.gpu(&set.reference()).is_some() {
            return Ok(());
        }
        let more = catalog.with_gpu_sets(vec![set.clone()]);
        let more = more.map_err(broken)?;
        let file = json!({"format": load::FORMAT, "kind": "gpu_sets", "records": [set]});
        let name = format!("{}-{}.json", set.id.0.replace('/', "-"), set.version);
        save(&self.folder.join("gpu_sets").join(name), &file)?;
        known.catalog = Arc::new(more);
        Ok(())
    }

    /// The computer's own card is that of `set`, read on `conditions`. A set of the same values that the catalogue has
    /// already is taken in its place.
    pub(crate) fn set_own(&self, set: &GpuSetRecord, on: Conditions) -> ApiResult<CatalogRef> {
        let mut known = self.known.write().unwrap_or_else(PoisonError::into_inner);
        let catalog = &known.catalog;
        // The kind of computer a card nobody knows is built into is only known from this one.
        let same = |has: &&GpuSetRecord| {
            let class = has.classes == set.classes || card_of(&catalog.gpu_cards, has).is_some();
            class && has.source.origin != Origin::Carried && same_values(has, set)
        };
        let has = catalog.gpu_sets.iter().find(same);
        let reference = has.unwrap_or(set).reference();
        if reference == set.reference() {
            self.keep(&mut known, set)?;
        }
        let own = Own {
            set: reference.clone(),
            on,
        };
        save(&own_file(&self.folder), &own)?;
        let mut catalog = Catalog::clone(&known.catalog);
        catalog.own = Some(own.set);
        known.catalog = Arc::new(catalog);
        known.on = Some(own.on);
        Ok(reference)
    }
}

fn own_file(folder: &Path) -> PathBuf {
    folder.join("this-computer.json")
}

fn files(folder: &Path) -> Vec<PathBuf> {
    let entries = std::fs::read_dir(folder).into_iter().flatten();
    let paths = entries.filter_map(|entry| Some(entry.ok()?.path()));
    let mut found: Vec<PathBuf> = paths
        .filter(|path| path.extension().is_some_and(|e| e == "json"))
        .collect();
    found.sort();
    found
}

fn sets_of(file: &Path) -> Result<Vec<GpuSetRecord>, CatalogError> {
    let refused = |problem: String| CatalogError {
        place: "file".into(),
        problem,
    };
    let text = std::fs::read_to_string(file).map_err(|e| refused(e.to_string()))?;
    match load::parse("file", &text)? {
        CatalogFile::GpuSets(sets) => Ok(sets),
        _ => Err(refused("no GPU sets".into())),
    }
}

fn save(path: &Path, value: &impl Serialize) -> ApiResult<()> {
    let bytes = serde_json::to_vec_pretty(value).unwrap_or_default();
    write_atomic(path, &bytes).map_err(|e| from_store(e.into()))
}

#[cfg(test)]
mod tests;
