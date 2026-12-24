//! Starts the profile "Shop", opens a page and stops the profile: `cargo run -p luzarix-browser --example quickstart`.

use luzarix_browser::api::events::profile::ProfileStateChanged;
use luzarix_browser::api::methods::profiles::info::RunStatus;
use serde_json::json;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (browser, mut events) =
        luzarix_browser::connect("quickstart/1.0", &["profile.state"]).await?;
    browser
        .raw("profiles.start", json!({"profile": "Shop"}))
        .await?;
    events
        .wait(|state: &ProfileStateChanged| state.status == RunStatus::Running)
        .await
        .ok_or("the service closed the connection")?;
    let page = json!({"profile": "Shop", "url": "https://example.com/login"});
    browser.raw("pages.open", page).await?;
    println!("the page is open");
    // Another program made the profile (`lbctl`, say), so stopping it takes `force`.
    let stop = json!({"profile": "Shop", "force": true});
    browser.raw("profiles.stop", stop).await?;
    Ok(())
}
