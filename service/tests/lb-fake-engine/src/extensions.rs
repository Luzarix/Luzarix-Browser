//! The extensions of a context, kept on disk in Chrome's form (`Default/Extensions/<id>/<version>_0`, `Secure
//! Preferences`), so that the service reads the same from a stopped profile as from a real engine's.

use std::path::{Path, PathBuf};

use lb_api::common::delivery::FilePath;
use lb_control::extensions::{ExtensionChanges, ExtensionPackage, InstalledExtension};
use lb_profile_schema::start::ExtensionId;
use serde_json::{Map, Value, json};

/// Chrome's `DISABLE_USER_ACTION`.
const SWITCHED_OFF: u64 = 1;

/// The extensions of one context.
#[derive(Debug, Default)]
pub struct Extensions {
    profile: PathBuf,
    settings: Map<String, Value>,
    pinned: Vec<String>,
}

impl Extensions {
    /// Reads those of the profile in `user_data`.
    pub fn of(user_data: &str) -> Extensions {
        let profile = Path::new(user_data).join("Default");
        let text = std::fs::read(profile.join("Secure Preferences")).unwrap_or_default();
        let stored: Value = serde_json::from_slice(&text).unwrap_or_default();
        let stored = &stored["extensions"];
        let pinned = stored["pinned_extensions"].as_array();
        Extensions {
            profile,
            settings: stored["settings"].as_object().cloned().unwrap_or_default(),
            pinned: pinned
                .into_iter()
                .flatten()
                .filter_map(|id| id.as_str().map(str::to_string))
                .collect(),
        }
    }

    /// What `contexts.open` asks for; gives the packages that could not be installed.
    pub fn prepare(&mut self, on: &[ExtensionId], changes: &ExtensionChanges) -> Vec<String> {
        let before = (self.settings.clone(), self.pinned.clone());
        let ids: Vec<ExtensionId> = self.settings.keys().cloned().map(ExtensionId).collect();
        for id in ids {
            self.switch(&id, on.contains(&id));
        }
        for id in &changes.remove {
            self.remove(id);
        }
        let failed = changes
            .install
            .iter()
            .filter_map(|package| self.install(package, on.contains(&package.id)).err())
            .collect();
        for (ids, pinned) in [(&changes.pin, true), (&changes.unpin, false)] {
            for id in ids {
                self.pin(id, pinned);
            }
        }
        if before != (self.settings.clone(), self.pinned.clone()) {
            self.save();
        }
        failed
    }

    /// Moves a package in.
    pub fn install(&mut self, package: &ExtensionPackage, on: bool) -> Result<(), String> {
        let from = Path::new(&package.folder.0);
        let manifest = manifest_in(from).ok_or("Manifest file is missing or unreadable")?;
        let version = manifest["version"].as_str().unwrap_or_default();
        let path = format!("{}\\{version}_0", package.id.0);
        let target = self.folder(&path);
        let _ = std::fs::remove_dir_all(&target);
        target
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| std::fs::rename(from, &target))
            .map_err(|e| e.to_string())?;
        let about = json!({"location": 1, "path": path, "from_webstore": package.from_store});
        self.settings.insert(package.id.0.clone(), about);
        self.switch(&package.id, on);
        Ok(())
    }

    /// Switches one on or off; false when there is none.
    pub fn switch(&mut self, id: &ExtensionId, on: bool) -> bool {
        let Some(about) = self.settings.get_mut(&id.0) else {
            return false;
        };
        about["disable_reasons"] = if on { json!([]) } else { json!([SWITCHED_OFF]) };
        true
    }

    /// Puts a button on the toolbar or takes it off.
    pub fn pin(&mut self, id: &ExtensionId, pinned: bool) {
        self.pinned.retain(|other| *other != id.0);
        if pinned {
            self.pinned.push(id.0.clone());
        }
    }

    /// Removes one with its files; false when there is none.
    pub fn remove(&mut self, id: &ExtensionId) -> bool {
        let _ = std::fs::remove_dir_all(self.folder(&id.0));
        self.pin(id, false);
        self.settings.remove(&id.0).is_some()
    }

    /// Every extension.
    pub fn list(&self) -> Vec<InstalledExtension> {
        let ids = self.settings.keys().cloned().map(ExtensionId);
        ids.filter_map(|id| self.get(&id)).collect()
    }

    /// One extension.
    pub fn get(&self, id: &ExtensionId) -> Option<InstalledExtension> {
        let folder = self.folder(self.settings.get(&id.0)?["path"].as_str()?);
        let manifest = manifest_in(&folder)?;
        let text = |key: &str| manifest[key].as_str().unwrap_or_default().to_string();
        Some(InstalledExtension {
            id: id.clone(),
            name: text("name"),
            version: text("version"),
            enabled: self.is_on(id),
            pinned: self.pinned.contains(&id.0),
            folder: FilePath(folder.to_string_lossy().into_owned()),
        })
    }

    /// The ones that are on.
    pub fn enabled(&self) -> Vec<ExtensionId> {
        let ids = self.settings.keys().cloned().map(ExtensionId);
        ids.filter(|id| self.is_on(id)).collect()
    }

    /// Writes the preferences.
    pub fn save(&self) {
        let text = json!({"extensions": {
            "settings": self.settings, "pinned_extensions": self.pinned,
        }});
        let _ = std::fs::create_dir_all(&self.profile);
        let _ = std::fs::write(self.profile.join("Secure Preferences"), text.to_string());
    }

    fn is_on(&self, id: &ExtensionId) -> bool {
        let reasons = self
            .settings
            .get(&id.0)
            .map(|about| &about["disable_reasons"]);
        reasons.is_some_and(|r| r.as_array().is_none_or(Vec::is_empty))
    }

    fn folder(&self, path: &str) -> PathBuf {
        self.profile
            .join("Extensions")
            .join(path.replace('\\', "/"))
    }
}

fn manifest_in(folder: &Path) -> Option<Value> {
    serde_json::from_slice(&std::fs::read(folder.join("manifest.json")).ok()?).ok()
}
