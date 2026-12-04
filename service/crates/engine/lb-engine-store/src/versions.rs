//! Ordering of engine versions and the service's semver check.

use lb_profile_schema::EngineVersion;

/// Sort key of an engine: Chromium version, then build number.
pub fn engine_key(version: &EngineVersion, build: Option<u32>) -> ([u32; 4], u32) {
    (version.parts().unwrap_or_default(), build.unwrap_or(0))
}

/// Whether `version` is older than `other`.
pub fn older(version: &EngineVersion, other: &EngineVersion) -> bool {
    version.parts().unwrap_or_default() < other.parts().unwrap_or_default()
}

fn semver(text: &str) -> [u64; 3] {
    let core = text.split(['-', '+']).next().unwrap_or_default();
    let mut parts = core.split('.').map(|part| part.parse::<u64>().unwrap_or(0));
    [
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    ]
}

/// Whether a service of version `service` may install an engine that needs `min_service`.
pub fn service_allows(service: &str, min_service: &str) -> bool {
    semver(service) >= semver(min_service)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_compare_by_number() {
        let a = EngineVersion("158.0.8127.107".into());
        let b = EngineVersion("158.0.8127.99".into());
        assert!(older(&b, &a));
        assert!(engine_key(&a, Some(2)) > engine_key(&a, Some(1)));
        assert!(service_allows("0.2.0", "0.1.9"));
        assert!(!service_allows("0.1.0", "0.2.0-rc1"));
    }
}
