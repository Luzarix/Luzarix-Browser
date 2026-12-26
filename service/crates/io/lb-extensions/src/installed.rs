//! The extensions of a closed profile, as its next start will have them: what Chrome's preferences list, with the
//! waiting changes ([`crate::pending`]) applied.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use lb_profile_schema::start::ExtensionId;
use lb_transfer::paths::safe_relative;
use serde_json::{Map, Value};

use crate::identity::is_id;
use crate::pending::Pending;
use crate::{icon, manifest};

/// Chromium's profile folder inside `user-data`.
const PROFILE: &str = "Default";

/// `ManifestLocation` values of extensions a user or a program installed: internal, two external kinds, unpacked, and
/// external with a download. The others are the browser's own, an administrator's or of a command line.
const LOCATIONS: [u64; 5] = [1, 2, 3, 4, 6];

/// An extension of a closed profile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Installed {
    /// Id.
    pub id: ExtensionId,
    /// Name in its default language.
    pub name: String,
    /// Version; empty when its files are not in the profile.
    pub version: String,
    /// Its button is on the toolbar.
    pub pinned: bool,
    /// Icon as a `data:` URL.
    pub icon: Option<String>,
    /// Installed by an earlier run, not only waiting for the next start.
    pub settled: bool,
    /// Its files, when they are in the profile.
    pub folder: Option<PathBuf>,
    /// From the Chrome Web Store.
    pub from_store: bool,
}

/// Whether the profile in `user_data` ever ran: Chromium's own profile folder is there.
pub fn ran(user_data: &Path) -> bool {
    user_data.join(PROFILE).exists()
}

/// The extensions of the profile in `user_data`, by name.
pub fn read(user_data: &Path) -> Vec<Installed> {
    let profile = user_data.join(PROFILE);
    let preferences =
        ["Preferences", "Secure Preferences"].map(|name| extensions_of(&profile, name));
    let pinned: Vec<&str> = preferences
        .iter()
        .filter_map(|p| p.get("pinned_extensions")?.as_array())
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    let pending = Pending::of(user_data);
    let mut found = BTreeMap::new();
    let settings = preferences
        .iter()
        .filter_map(|p| p.get("settings")?.as_object());
    for (id, about) in settings.flatten() {
        let id = ExtensionId(id.clone());
        if is_id(&id.0)
            && !pending.removed(&id)
            && let Some(mut one) = settled(&profile, &id, about)
        {
            one.pinned = pinned.contains(&id.0.as_str());
            found.insert(id, one);
        }
    }
    for (id, waiting) in pending.packages() {
        let one = found.entry(id.clone()).or_insert_with(|| Installed {
            id: id.clone(),
            name: String::new(),
            version: String::new(),
            pinned: false,
            icon: None,
            settled: false,
            folder: None,
            from_store: false,
        });
        one.name.clone_from(&waiting.name);
        one.version.clone_from(&waiting.version);
        one.icon = icon_in(&pending.files(id));
        one.folder = Some(pending.files(id));
        one.from_store = waiting.from_store;
    }
    let mut all: Vec<Installed> = found.into_values().collect();
    for one in &mut all {
        one.pinned = pending.pinned(&one.id).unwrap_or(one.pinned);
    }
    all.sort_by(|a, b| (&a.name, &a.id).cmp(&(&b.name, &b.id)));
    all
}

/// The icon of the extension in `folder`.
pub fn icon_in(folder: &Path) -> Option<String> {
    icon::of(folder, &manifest::read(folder).ok()?)
}

/// `extensions` of a preferences file.
fn extensions_of(profile: &Path, name: &str) -> Map<String, Value> {
    let bytes = std::fs::read(profile.join(name)).unwrap_or_default();
    let mut document: Value = serde_json::from_slice(&bytes).unwrap_or_default();
    match document.get_mut("extensions").map(Value::take) {
        Some(Value::Object(extensions)) => extensions,
        _ => Map::new(),
    }
}

/// An installed extension; None for the browser's own and for one whose files are gone.
fn settled(profile: &Path, id: &ExtensionId, about: &Value) -> Option<Installed> {
    let location = about.get("location")?.as_u64()?;
    if !LOCATIONS.contains(&location) {
        return None;
    }
    let path = about.get("path")?.as_str()?;
    let from_store = about.get("from_webstore").and_then(Value::as_bool);
    let one = |name: String, version: String, icon, folder| Installed {
        id: id.clone(),
        name,
        version,
        pinned: false,
        icon,
        settled: true,
        folder,
        from_store: from_store.unwrap_or_default(),
    };
    let Some(folder) = folder_in(profile, path) else {
        // Loaded by the user from a folder of the computer: nothing outside the profile is read.
        let last = path.rsplit(['/', '\\']).next().unwrap_or(path);
        return Some(one(last.to_string(), String::new(), None, None));
    };
    let manifest = manifest::read(&folder).ok()?;
    let icon = icon::of(&folder, &manifest);
    Some(one(manifest.name, manifest.version, icon, Some(folder)))
}

/// The folder of an extension when it is inside the profile: its path is relative to `Extensions`, or whole.
fn folder_in(profile: &Path, path: &str) -> Option<PathBuf> {
    let relative = path.replace('\\', "/");
    if safe_relative(&relative) {
        return Some(profile.join("Extensions").join(relative));
    }
    let inside = Path::new(path).strip_prefix(profile).ok()?;
    let inside = inside.to_str()?.replace('\\', "/");
    safe_relative(&inside).then(|| profile.join(inside))
}
