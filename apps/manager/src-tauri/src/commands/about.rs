//! The About section: the manager's version and the notices of the project and its third-party parts.

use serde::Serialize;

/// What the About section shows.
#[derive(Debug, Clone, Serialize)]
pub struct About {
    /// The manager's version.
    pub version: &'static str,
    /// The project's licence (SPDX).
    pub license: &'static str,
    /// The repository's `NOTICE`: copyright and every third-party part with its licence and source.
    pub notice: &'static str,
}

/// The manager's version and `NOTICE`, built into the program.
#[tauri::command]
pub fn about_info() -> About {
    About {
        version: env!("CARGO_PKG_VERSION"),
        license: "Apache-2.0",
        notice: include_str!("../../../../../NOTICE"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_notice_names_the_geolocation_database_it_must_credit() {
        let about = about_info();
        assert!(about.notice.starts_with("Luzarix Browser"));
        assert!(
            about.notice.contains("DB-IP")
                && about.notice.contains("Creative Commons Attribution 4.0")
        );
    }
}
