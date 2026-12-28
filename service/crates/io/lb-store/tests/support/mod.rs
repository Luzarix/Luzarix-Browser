//! Helpers of the store tests.

#![allow(dead_code, unreachable_pub)]

use std::path::PathBuf;

use lb_profile_schema::profile::ProfileName;
use lb_profile_schema::{Profile, ProfileId};

/// A fresh folder under the system's temporary folder.
pub fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("lb-store-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("scratch folder");
    dir
}

/// The minimal example profile with a new id and name.
pub fn profile(name: &str) -> Profile {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../docs/reference/examples/profile-minimal.json");
    let mut profile: Profile =
        serde_json::from_str(&std::fs::read_to_string(path).expect("example")).expect("parses");
    profile.id = ProfileId(uuid::Uuid::new_v4());
    profile.name = ProfileName(name.to_string());
    profile
}
