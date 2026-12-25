//! What a profile's files know of the computer they were on: folders of its disk (with the name of its user), its
//! printers, the networks it was connected to. None of it is the profile's, and at the recipient it would be wrong, so a
//! transfer leaves it out; the engine fills in its own at the next start. Everything else of the same files travels
//! unchanged.

use std::path::Path;

use serde_json::Value;

/// Files of `user-data`, each with the members that stay at the sender's.
const LEFT_BEHIND: &[(&str, &[&[&str]])] = &[
    (
        "Default/Preferences",
        &[
            &["download", "default_directory"],
            &["savefile", "default_directory"],
            &["selectfile", "last_directory"],
            &["printing", "print_preview_sticky_settings"],
        ],
    ),
    (
        "Default/Network/Network Persistent State",
        &[&["net", "network_qualities"]],
    ),
];

/// The profile's file `relative`, which lies at `original`, without the sender's computer; None when it has nothing of
/// it, or is no JSON: then it travels as it is.
pub fn cleared(relative: &str, original: &Path) -> std::io::Result<Option<Vec<u8>>> {
    let Some((_, members)) = LEFT_BEHIND.iter().find(|(file, _)| *file == relative) else {
        return Ok(None);
    };
    let Ok(mut document) = serde_json::from_slice::<Value>(&std::fs::read(original)?) else {
        return Ok(None);
    };
    let mut changed = false;
    for member in *members {
        changed |= remove(&mut document, member);
    }
    changed
        .then(|| serde_json::to_vec(&document).map_err(Into::into))
        .transpose()
}

/// Removes the member at `path`; whether it was there.
fn remove(document: &mut Value, path: &[&str]) -> bool {
    let Some((last, folders)) = path.split_last() else {
        return false;
    };
    let mut at = document;
    for folder in folders {
        match at.get_mut(folder) {
            Some(inner) => at = inner,
            None => return false,
        }
    }
    at.as_object_mut()
        .is_some_and(|members| members.remove(*last).is_some())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn left(name: &str, relative: &str, content: &[u8]) -> Option<Vec<u8>> {
        let original =
            std::env::temp_dir().join(format!("lb-machine-state-{name}-{}", std::process::id()));
        std::fs::write(&original, content).expect("write");
        let cleared = cleared(relative, &original).expect("read");
        assert_eq!(std::fs::read(&original).expect("read"), content);
        let _ = std::fs::remove_file(&original);
        cleared
    }

    #[test]
    fn folders_printers_and_networks_stay_at_the_senders() {
        let preferences = json!({
            "download": {"default_directory": "C:\\Users\\anna\\Downloads", "directory_upgrade": true},
            "selectfile": {"last_directory": "C:\\Users\\anna\\Desktop"},
            "printing": {"print_preview_sticky_settings": {"appState": "{}"}},
            "profile": {"last_engagement_time": "13442565354540650"},
        });
        let after = left(
            "preferences",
            "Default/Preferences",
            preferences.to_string().as_bytes(),
        )
        .expect("changed");
        let after: Value = serde_json::from_slice(&after).expect("JSON");
        assert_eq!(
            after,
            json!({"download": {"directory_upgrade": true}, "selectfile": {}, "printing": {},
                   "profile": {"last_engagement_time": "13442565354540650"}})
        );
        let state = json!({"net": {"network_qualities": {"CAASABiAgICA": "4G"},
                           "http_server_properties": {"servers": [], "version": 5}}});
        let after = left(
            "network",
            "Default/Network/Network Persistent State",
            state.to_string().as_bytes(),
        )
        .expect("changed");
        let after: Value = serde_json::from_slice(&after).expect("JSON");
        assert_eq!(
            after,
            json!({"net": {"http_server_properties": {"servers": [], "version": 5}}})
        );
    }

    #[test]
    fn everything_else_is_untouched() {
        let spaced = br#"{ "profile" : { "name": "Person 1" } }"#;
        assert_eq!(left("nothing", "Default/Preferences", spaced), None);
        assert_eq!(left("broken", "Default/Preferences", b"{"), None);
        let other = br#"{ "download": {"default_directory": "C:\\x"} }"#;
        assert_eq!(left("other", "Default/Secure Preferences", other), None);
    }
}
