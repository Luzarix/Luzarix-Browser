//! The rotation link of a mobile proxy: an HTTP GET to the provider's URL that changes the proxy's exit IP. It is
//! called directly (providers expect it from anywhere), never through the proxy it changes.

use std::time::Duration;

/// Calls `url`; succeeds on a `2xx` answer within `limit`.
pub async fn rotate(url: &str, limit: Duration) -> Result<(), String> {
    let parsed = reqwest::Url::parse(url).map_err(|e| format!("{url}: {e}"))?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err(format!("{url}: not an http(s) link"));
    }
    let client = reqwest::Client::builder()
        .timeout(limit)
        .build()
        .map_err(|e| e.to_string())?;
    let answer = client
        .get(parsed)
        .send()
        .await
        .map_err(|e| format!("{url}: {e}"))?;
    if answer.status().is_success() {
        Ok(())
    } else {
        Err(format!("{url}: HTTP {}", answer.status()))
    }
}
