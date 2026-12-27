//! Paths inside a transfer file: `profiles/<id>/{profile.json, state.json, key, proxy.json, gpu-set.json,
//! data/<path>}`, relative, `/`-separated, no `..`, no absolute paths, no drive letters, no control characters.

use lb_profile_schema::ProfileId;

/// The catalogue record of a profile's graphics card.
pub(crate) const GPU_SET: &str = "gpu-set.json";

/// What an archive path is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntryKind {
    /// `profile.json`.
    Passport,
    /// `state.json`.
    State,
    /// The 32-byte data key.
    Key,
    /// `proxy.json`.
    Proxy,
    /// `gpu-set.json`.
    GpuSet,
    /// A file of `user-data` at this relative path.
    Data(String),
}

/// The archive path of an entry.
pub fn archive_path(id: &ProfileId, kind: &EntryKind) -> String {
    let tail = match kind {
        EntryKind::Passport => "profile.json".to_string(),
        EntryKind::State => "state.json".to_string(),
        EntryKind::Key => "key".to_string(),
        EntryKind::Proxy => "proxy.json".to_string(),
        EntryKind::GpuSet => GPU_SET.to_string(),
        EntryKind::Data(path) => format!("data/{path}"),
    };
    format!("profiles/{}/{tail}", id.0)
}

/// A device name of Windows (`CON`, `NUL`, `COM1`, … with or without an extension), never a file name here.
fn device_name(part: &str) -> bool {
    let stem = part
        .split('.')
        .next()
        .unwrap_or_default()
        .to_ascii_uppercase();
    matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (stem.len() == 4
            && (stem.starts_with("COM") || stem.starts_with("LPT"))
            && stem.as_bytes()[3].is_ascii_digit())
}

fn safe_part(part: &str) -> bool {
    !part.is_empty()
        && part != "."
        && part != ".."
        && !part.ends_with(['.', ' '])
        && !device_name(part)
}

/// Whether `path` is a relative path with `/` that names a file below its folder on every system.
pub fn safe_relative(path: &str) -> bool {
    !path.is_empty()
        && !path.starts_with('/')
        && !path
            .chars()
            .any(|c| matches!(c, '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') || c.is_control())
        && path.split('/').all(safe_part)
}

/// Splits an archive path into its profile and kind; None for anything else.
pub fn parse(path: &str) -> Option<(ProfileId, EntryKind)> {
    let rest = path.strip_prefix("profiles/")?;
    let (id, tail) = rest.split_once('/')?;
    let id = ProfileId(id.parse().ok()?);
    if !safe_relative(tail) {
        return None;
    }
    let kind = match tail {
        "profile.json" => EntryKind::Passport,
        "state.json" => EntryKind::State,
        "key" => EntryKind::Key,
        "proxy.json" => EntryKind::Proxy,
        GPU_SET => EntryKind::GpuSet,
        other => EntryKind::Data(other.strip_prefix("data/")?.to_string()),
    };
    Some((id, kind))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hostile_paths_are_refused() {
        let id = "0b9d5c1e-4a3f-4f43-9c8e-1d2f3a4b5c6d";
        assert!(parse(&format!("profiles/{id}/data/Default/Network/Cookies")).is_some());
        for bad in [
            "data/../../evil",
            "data/C:/evil",
            "data//x",
            "data/a\\b",
            "data/./x",
            "other",
            "data/",
        ] {
            assert_eq!(parse(&format!("profiles/{id}/{bad}")), None, "{bad}");
        }
        assert_eq!(parse("profiles/not-a-uuid/profile.json"), None);
        assert_eq!(parse("/etc/passwd"), None);
    }
}
