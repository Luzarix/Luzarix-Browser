//! The HTTP side of a component: the client with Chrome's user agent, the update check, and the package fetched with
//! its size limit and the SHA-256 the server named.

use std::time::Duration;

use sha2::{Digest, Sha256};

use super::Requester;
use super::omaha::Package;
use crate::error::{UpdateError, UpdateProblem};

fn network(what: &str, error: reqwest::Error) -> UpdateError {
    UpdateError::new(UpdateProblem::Network, format!("{what}: {error}"))
}

/// Chrome's reduced user agent of the engine's major version.
fn user_agent(chrome_version: &str) -> String {
    let major = chrome_version.split('.').next().unwrap_or("0");
    format!(
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/{major}.0.0.0 \
         Safari/537.36"
    )
}

/// The client of one refresh.
pub(super) fn client(requester: &Requester) -> Result<reqwest::Client, UpdateError> {
    reqwest::Client::builder()
        .user_agent(user_agent(&requester.chrome_version))
        .connect_timeout(Duration::from_secs(20))
        .timeout(Duration::from_secs(300))
        .build()
        .map_err(|e| network("the HTTP client", e))
}

/// The server's answer to the update check `body`.
pub(super) async fn check(
    client: &reqwest::Client,
    url: &str,
    body: &serde_json::Value,
) -> Result<String, UpdateError> {
    let failed = |e| network("the update check", e);
    client
        .post(url)
        .header(reqwest::header::CONTENT_TYPE, "application/json")
        .body(body.to_string())
        .send()
        .await
        .and_then(|r| r.error_for_status())
        .map_err(failed)?
        .text()
        .await
        .map_err(failed)
}

/// The bytes of `package`, at most `limit` of them, with the SHA-256 the server named.
pub(super) async fn package(
    client: &reqwest::Client,
    package: &Package,
    limit: usize,
) -> Result<Vec<u8>, UpdateError> {
    let failed = |e| network("the download", e);
    let mut response = client
        .get(&package.url)
        .send()
        .await
        .and_then(|r| r.error_for_status())
        .map_err(failed)?;
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(failed)? {
        bytes.extend_from_slice(&chunk);
        if bytes.len() > limit {
            return Err(UpdateError::new(
                UpdateProblem::Hash,
                "the package is too large",
            ));
        }
    }
    if crate::download::hex(&Sha256::digest(&bytes)) != package.sha256 {
        return Err(UpdateError::new(
            UpdateProblem::Hash,
            "the SHA-256 of the package does not match the update server's",
        ));
    }
    Ok(bytes)
}
