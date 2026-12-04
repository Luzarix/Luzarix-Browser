//! `os.build_matches_version` (error): the build belongs to the version (Client Hints derive the platform version from it): Windows 11 from build 22000, Windows 10 below it; the full macOS version starts with the major version.

use crate::context::{Context, describe, finding};
use crate::rules::Check;
use lb_profile_schema::device::os::OsName;
use lb_profile_schema::validation::{Finding, Level, Rule};

/// The rule.
#[derive(Debug)]
pub struct This;

impl Check for This {
    fn rule(&self) -> Rule {
        describe(
            "os.build_matches_version",
            Level::Error,
            &["device.os.version", "device.os.build"],
        )
    }

    fn check(&self, context: &Context<'_>) -> Vec<Finding> {
        let os = &context.profile.device.os;
        let major: u32 = os
            .build
            .0
            .split('.')
            .next()
            .and_then(|b| b.parse().ok())
            .unwrap_or(0);
        let fits = match (os.name, os.version.0.as_str()) {
            (OsName::Windows, "11") => major >= 22000,
            (OsName::Windows, "10") => (10240..22000).contains(&major),
            (OsName::Windows, _) => false,
            (OsName::Macos, version) => os.build.0.split('.').next() == Some(version),
        };
        if fits {
            Vec::new()
        } else {
            vec![finding(
                &self.rule(),
                "device.os.build",
                &[
                    ("version", os.version.0.clone()),
                    ("build", os.build.0.clone()),
                ],
            )]
        }
    }
}
