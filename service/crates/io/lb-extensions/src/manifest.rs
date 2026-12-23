//! The part of `manifest.json` the service needs, read as Chrome reads it: comments and a byte order mark are allowed.

use std::path::Path;

use serde_json::{Map, Value};

use crate::error::{ExtensionError, ExtensionProblem, ExtensionResult};
use crate::identity::key_from_text;
use crate::messages;
use crate::tree::MANIFEST;

/// Largest manifest read.
const MAX_MANIFEST: u64 = 4 << 20;

/// Longest name shown.
const MAX_NAME: usize = 200;

/// What a manifest says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
    /// Name in the default language.
    pub name: String,
    /// Version.
    pub version: String,
    /// Public key, when the author put one in.
    pub key: Option<Vec<u8>>,
    /// Icon files by their size.
    pub icons: Vec<(u32, String)>,
}

fn refused(message: impl Into<String>) -> ExtensionError {
    ExtensionError::new(ExtensionProblem::Manifest, message)
}

/// Reads and checks the manifest of the extension in `folder`.
pub fn read(folder: &Path) -> ExtensionResult<Manifest> {
    let path = folder.join(MANIFEST);
    let size = std::fs::metadata(&path)
        .map_err(|_| refused("there is no manifest.json in the extension's folder"))?
        .len();
    if size > MAX_MANIFEST {
        return Err(refused("manifest.json is larger than 4 MiB"));
    }
    let bytes = std::fs::read(&path).map_err(|e| ExtensionError::io(MANIFEST, &e))?;
    let value: Value = serde_json::from_str(&plain_json(&bytes))
        .map_err(|e| refused(format!("manifest.json is not JSON: {e}")))?;
    let Value::Object(manifest) = value else {
        return Err(refused("manifest.json is not an object"));
    };
    check_kind(&manifest)?;
    let texts = messages::of(folder, &manifest);
    Ok(Manifest {
        name: name_of(&manifest, &texts)?,
        version: version_of(&manifest)?,
        key: key_of(&manifest)?,
        icons: icons_of(&manifest),
    })
}

fn check_kind(manifest: &Map<String, Value>) -> ExtensionResult<()> {
    if manifest.contains_key("theme") {
        return Err(refused("this is a theme, not an extension"));
    }
    if manifest.contains_key("app") {
        return Err(refused("Chrome apps are not supported any more"));
    }
    match manifest.get("manifest_version").and_then(Value::as_u64) {
        Some(2 | 3) => Ok(()),
        _ => Err(refused("manifest_version must be 2 or 3")),
    }
}

fn name_of(manifest: &Map<String, Value>, texts: &Map<String, Value>) -> ExtensionResult<String> {
    let name = manifest.get("name").and_then(Value::as_str);
    let name = messages::resolve(name.unwrap_or_default(), texts);
    let name: String = name
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .take(MAX_NAME)
        .collect();
    let name = name.trim();
    if name.is_empty() {
        return Err(refused("the manifest has no name"));
    }
    Ok(name.to_string())
}

fn version_of(manifest: &Map<String, Value>) -> ExtensionResult<String> {
    let version = manifest.get("version").and_then(Value::as_str);
    version
        .filter(|v| numbers(v).is_some())
        .map(str::to_string)
        .ok_or_else(|| refused("the version must be one to four numbers with dots between them"))
}

/// The one to four numbers of a version.
fn numbers(version: &str) -> Option<Vec<u32>> {
    let parts: Option<Vec<u32>> = version.split('.').map(|part| part.parse().ok()).collect();
    parts.filter(|parts| parts.len() <= 4 && !version.contains('+'))
}

/// Whether version `a` is lower than `b`; missing numbers count as zero.
pub fn older(a: &str, b: &str) -> bool {
    let four = |version: &str| {
        let mut parts = numbers(version).unwrap_or_default();
        parts.resize(4, 0);
        parts
    };
    four(a) < four(b)
}

fn key_of(manifest: &Map<String, Value>) -> ExtensionResult<Option<Vec<u8>>> {
    match manifest.get("key") {
        None => Ok(None),
        Some(key) => key
            .as_str()
            .and_then(key_from_text)
            .map(Some)
            .ok_or_else(|| refused("the key in the manifest is not a public key")),
    }
}

/// `icons`, else the icons of the toolbar button.
fn icons_of(manifest: &Map<String, Value>) -> Vec<(u32, String)> {
    let button = ["action", "browser_action", "page_action"]
        .iter()
        .find_map(|key| manifest.get(*key)?.get("default_icon"));
    [manifest.get("icons"), button]
        .into_iter()
        .flatten()
        .map(sizes_of)
        .find(|icons| !icons.is_empty())
        .unwrap_or_default()
}

fn sizes_of(icons: &Value) -> Vec<(u32, String)> {
    if let Some(path) = icons.as_str() {
        return vec![(0, path.to_string())];
    }
    let mut found: Vec<(u32, String)> = icons
        .as_object()
        .into_iter()
        .flatten()
        .filter_map(|(size, path)| Some((size.parse().ok()?, path.as_str()?.to_string())))
        .collect();
    found.sort();
    found
}

/// JSON text without a byte order mark and without `//` and `/* */` comments outside strings.
pub(crate) fn plain_json(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    let mut chars = text.trim_start_matches('\u{feff}').chars().peekable();
    let mut out = String::with_capacity(text.len());
    let mut quoted = false;
    while let Some(c) = chars.next() {
        match (c, chars.peek().copied()) {
            ('\\', Some(_)) if quoted => {
                out.push(c);
                out.extend(chars.next());
            }
            ('"', _) => {
                quoted = !quoted;
                out.push(c);
            }
            ('/', Some('/')) if !quoted => while chars.next_if(|c| *c != '\n').is_some() {},
            ('/', Some('*')) if !quoted => {
                let mut last = ' ';
                chars.next();
                for c in chars.by_ref() {
                    if last == '*' && c == '/' {
                        break;
                    }
                    last = c;
                }
            }
            _ => out.push(c),
        }
    }
    out
}
