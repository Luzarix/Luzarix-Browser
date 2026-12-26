//! The update check of a component, as Chromium's component updater sends it (update protocol 3.1 in JSON), under
//! the service's own updater name; and the server's answer: no update, or the package to fetch.

use serde_json::{Value, json};

use super::Requester;
use crate::error::{UpdateError, UpdateProblem};

/// A newer package named by the server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Package {
    /// The component version (only digits and dots).
    pub(super) version: String,
    /// Where to fetch it (an `https` mirror when the server names one).
    pub(super) url: String,
    /// Its SHA-256, lowercase hex.
    pub(super) sha256: String,
}

/// What the server says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Answer {
    /// The installed version is the newest.
    Current,
    /// A package to fetch.
    Update(Package),
}

/// The values of the OS and architecture in the protocol: `@os`, `arch`, `nacl_arch`, `os.platform`, `os.arch`.
fn platform() -> (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
) {
    let (arch, nacl, os_arch) = if cfg!(target_arch = "aarch64") {
        ("arm64", "arm", "arm64")
    } else {
        ("x64", "x86-64", "x86_64")
    };
    if cfg!(target_os = "macos") {
        ("mac", arch, nacl, "Mac OS X", os_arch)
    } else {
        ("win", arch, nacl, "Windows", os_arch)
    }
}

/// The request body for the component `app_id`; `installed` is the version the service has (none: `0.0.0.0`).
pub(super) fn request(app_id: &str, requester: &Requester, installed: Option<&str>) -> Value {
    let (os, arch, nacl, os_platform, os_arch) = platform();
    let os_version = requester
        .os_build
        .as_deref()
        .map_or_else(|| "10.0".to_string(), |build| format!("10.0.{build}"));
    json!({"request": {
        "@os": os, "@updater": "luzarix", "acceptformat": "crx3", "protocol": "3.1",
        "arch": arch, "nacl_arch": nacl, "dedup": "cr",
        "prodversion": requester.chrome_version, "updaterversion": requester.chrome_version,
        "os": {"arch": os_arch, "platform": os_platform, "version": os_version},
        "app": [{"appid": app_id, "version": installed.unwrap_or("0.0.0.0"), "updatecheck": {}, "ping": {"r": -2}}],
    }})
}

fn refused(message: impl Into<String>) -> UpdateError {
    UpdateError::new(UpdateProblem::Network, message)
}

/// A version (one to four numbers, as Chromium allows) that is safe as a folder name.
pub(super) fn plain_version(version: &str) -> bool {
    let parts: Vec<&str> = version.split('.').collect();
    parts.len() <= 4
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.len() <= 6 && p.bytes().all(|b| b.is_ascii_digit()))
}

/// Reads the server's answer (its `)]}'` guard line comes first).
pub(super) fn answer(text: &str) -> Result<Answer, UpdateError> {
    let start = text
        .find('{')
        .ok_or_else(|| refused("the update server's answer is not JSON"))?;
    let reply: Value = serde_json::from_str(&text[start..])
        .map_err(|e| refused(format!("the update server's answer is broken: {e}")))?;
    let check = &reply["response"]["app"][0]["updatecheck"];
    match check["status"].as_str() {
        Some("noupdate") => Ok(Answer::Current),
        Some("ok") => package(check).map(Answer::Update),
        other => Err(UpdateError::new(
            UpdateProblem::NotFound,
            format!(
                "the update server has none for this computer ({})",
                other.unwrap_or("no status")
            ),
        )),
    }
}

fn package(check: &Value) -> Result<Package, UpdateError> {
    let manifest = &check["manifest"];
    let file = &manifest["packages"]["package"][0];
    let version = manifest["version"].as_str().unwrap_or_default();
    let name = file["name"].as_str().unwrap_or_default();
    let sha256 = file["hash_sha256"].as_str().unwrap_or_default();
    if !plain_version(version) || name.is_empty() || name.contains(['/', '\\']) {
        return Err(refused("the update server named no usable package"));
    }
    if sha256.len() != 64 || !sha256.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(refused(
            "the update server named no SHA-256 for the package",
        ));
    }
    let bases: Vec<&str> = check["urls"]["url"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|url| url["codebase"].as_str())
        .collect();
    let base = bases
        .iter()
        .find(|base| base.starts_with("https://"))
        .or_else(|| bases.first())
        .ok_or_else(|| refused("the update server named no download address"))?;
    Ok(Package {
        version: version.to_string(),
        url: format!("{base}{name}"),
        sha256: sha256.to_ascii_lowercase(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const APP_ID: &str = "oimompecagnajdejgnnjijobebaeigek";
    const HASH: &str = "4e5c7f2d33a7d5bfa91ae1c0ab0b1d7f7d2d9a8e8f6b3c2a1d0e9f8a7b6c5d4e";

    fn update(version: &str) -> String {
        format!(
            ")]}}'\n{{\"response\": {{\"protocol\": \"3.1\", \"app\": [{{\"appid\": \"{APP_ID}\", \"status\": \"ok\", \
             \"updatecheck\": {{\"status\": \"ok\", \"urls\": {{\"url\": [{{\"codebase\": \"http://dl.example/c/\"}}, \
             {{\"codebase\": \"https://dl.example/c/\"}}]}}, \"manifest\": {{\"version\": \"{version}\", \
             \"packages\": {{\"package\": [{{\"name\": \"cdm_all.crx3\", \"hash_sha256\": \"{HASH}\"}}]}}}}}}}}]}}}}"
        )
    }

    #[test]
    fn the_request_names_the_component_and_the_version() {
        let requester = Requester {
            chrome_version: "159.0.8154.58".into(),
            os_build: Some("26200".into()),
        };
        let body = request(APP_ID, &requester, Some("4.10.3112.0"));
        assert_eq!(body["request"]["app"][0]["appid"], APP_ID);
        assert_eq!(body["request"]["app"][0]["version"], "4.10.3112.0");
        assert_eq!(body["request"]["prodversion"], "159.0.8154.58");
        assert_eq!(body["request"]["@updater"], "luzarix");
        assert_eq!(body["request"]["os"]["version"], "10.0.26200");
        assert_eq!(
            request(APP_ID, &requester, None)["request"]["app"][0]["version"],
            "0.0.0.0"
        );
    }

    #[test]
    fn an_update_names_an_https_package() {
        let expected = Package {
            version: "4.10.3112.0".into(),
            url: "https://dl.example/c/cdm_all.crx3".into(),
            sha256: HASH.into(),
        };
        assert_eq!(
            answer(&update("4.10.3112.0")).ok(),
            Some(Answer::Update(expected))
        );
    }

    #[test]
    fn no_update_and_odd_answers() {
        let current =
            ")]}'\n{\"response\": {\"app\": [{\"updatecheck\": {\"status\": \"noupdate\"}}]}}";
        assert_eq!(answer(current).ok(), Some(Answer::Current));
        assert!(answer(&update("../4.10.3112.0")).is_err());
        assert!(answer(&update("1.113.1")).is_ok(), "an extension's version");
        assert!(answer(&update("4.10/..")).is_err());
        assert!(answer(&update("4.10.3112.0.1")).is_err());
        assert!(answer("no").is_err());
        let error = ")]}'\n{\"response\": {\"app\": [{\"updatecheck\": {\"status\": \"error-unknownApplication\"}}]}}";
        assert_eq!(
            answer(error).err().map(|e| e.problem),
            Some(UpdateProblem::NotFound)
        );
    }
}
