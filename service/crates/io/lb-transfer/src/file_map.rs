//! The profile file map (`engine/profile-files.json`, `lbx-files/1`): the first rule whose glob matches a path of the
//! engine's `user-data` folder gives its class and transfer part. `*` matches within a name, `**` any folders.

use lb_formats::file_map::{FileMap, FileRule};

/// The map of the engine this service is built for.
pub fn builtin() -> FileMap {
    serde_json::from_str(include_str!("../../../../../engine/profile-files.json")).unwrap_or_else(
        |_| FileMap {
            format: Default::default(),
            chromium_major: 0,
            rules: Vec::new(),
        },
    )
}

/// The rule of a `/`-separated path relative to `user-data`, or None when the map does not know it.
pub fn classify<'a>(map: &'a FileMap, path: &str) -> Option<&'a FileRule> {
    let parts: Vec<&str> = path.split('/').collect();
    map.rules
        .iter()
        .find(|rule| matches(&rule.glob.split('/').collect::<Vec<_>>(), &parts))
}

fn matches(glob: &[&str], path: &[&str]) -> bool {
    match (glob.first(), path.first()) {
        (None, None) => true,
        (Some(&"**"), _) => {
            matches(&glob[1..], path) || (!path.is_empty() && matches(glob, &path[1..]))
        }
        (Some(part), Some(name)) => name_matches(part, name) && matches(&glob[1..], &path[1..]),
        _ => false,
    }
}

fn name_matches(pattern: &str, name: &str) -> bool {
    match pattern.split_once('*') {
        None => pattern == name,
        Some((head, tail)) => {
            name.starts_with(head)
                && (0..=name.len() - head.len()).any(|skip| {
                    name.is_char_boundary(head.len() + skip)
                        && name_matches(tail, &name[head.len() + skip..])
                })
        }
    }
}

/// Files of a `user-data` folder the map does not know (a new engine version must classify them before it ships).
pub fn unmapped(map: &FileMap, user_data: &std::path::Path) -> Vec<String> {
    crate::export::collect::files_under(user_data)
        .into_iter()
        .filter(|path| classify(map, path).is_none())
        .collect()
}

/// The site a file belongs to, when its folder names one (`IndexedDB/https_web.example.com_0.indexeddb.leveldb`).
pub fn site_of(path: &str) -> Option<String> {
    path.split('/').find_map(|part| {
        let origin = part
            .strip_suffix(".indexeddb.leveldb")
            .or_else(|| part.strip_suffix(".indexeddb.blob"))?;
        let rest = origin
            .strip_prefix("https_")
            .or_else(|| origin.strip_prefix("http_"))?;
        let (host, port) = rest.rsplit_once('_')?;
        (port.bytes().all(|b| b.is_ascii_digit()) && !host.is_empty()).then(|| host.to_string())
    })
}

/// The extension a file belongs to (`Default/Extensions/<id>/…`, `Default/Local Extension Settings/<id>/…`, a package
/// that waits for the next start in `Extension Packages/<id>/…`).
pub fn extension_of(path: &str) -> Option<String> {
    let parts: Vec<&str> = path.split('/').collect();
    parts.windows(2).find_map(|pair| {
        let folder = matches!(
            pair[0],
            "Extensions"
                | "Extension Packages"
                | "Local Extension Settings"
                | "Sync Extension Settings"
        );
        let id = pair[1].len() == 32 && pair[1].bytes().all(|b| (b'a'..=b'p').contains(&b));
        (folder && id).then(|| pair[1].to_string())
    })
}

#[cfg(test)]
mod tests {
    use lb_formats::file_map::FileClass;

    use super::*;

    #[test]
    fn known_files_and_sites() {
        let map = builtin();
        assert_eq!(
            classify(&map, "Default/Network/Cookies").map(|r| r.class),
            Some(FileClass::Data)
        );
        assert_eq!(
            classify(&map, "Default/Cache/Cache_Data/f_000001").map(|r| r.class),
            Some(FileClass::Cache)
        );
        assert_eq!(
            classify(&map, "lockfile").map(|r| r.class),
            Some(FileClass::Local)
        );
        assert!(classify(&map, "Default/Something New").is_none());
        let site =
            site_of("Default/IndexedDB/https_web.example.com_0.indexeddb.leveldb/000005.ldb");
        assert_eq!(site.as_deref(), Some("web.example.com"));
        let id = "abcdefghijklmnopabcdefghijklmnop";
        assert_eq!(
            extension_of(&format!("Default/Extensions/{id}/1.0/manifest.json")).as_deref(),
            Some(id)
        );
        let waiting = format!("Extension Packages/{id}/manifest.json");
        assert_eq!(extension_of(&waiting).as_deref(), Some(id));
        assert_eq!(
            classify(&map, &waiting).map(|r| r.class),
            Some(FileClass::Data)
        );
    }
}
