//! `profiles start --wait`: from the answer `starting` to a profile that runs, or to the reason why it does not.

use lb_api_client::ApiClient;
use serde_json::{Value, json};

/// The event that tells how a start goes on (the connection listens to it).
pub(crate) const STATE: &str = "profile.state";

/// The answer of `profiles.get` once the profile that `started` names runs.
pub(crate) async fn running(api: &mut ApiClient, started: &Value) -> Result<Value, String> {
    let id = started["profile"]["id"].clone();
    // The engine, too, when the computer has none yet: that is a download of some minutes.
    if started["waiting_for"] == "engine" {
        eprintln!("lbctl: the browser engine is downloaded first");
    }
    let mut status = started["status"].clone();
    while status != "running" {
        let Some((name, state)) = api.events.recv().await else {
            return Err("the service ended".into());
        };
        if name != STATE || state["id"] != id {
            continue;
        }
        status = state["status"].clone();
        if state["waiting_for"] == "tor" {
            eprintln!("lbctl: the program connects to the Tor network first");
        }
        if status == "stopped" || status == "crashed" {
            let why = state["error"].as_str().unwrap_or("it was stopped");
            return Err(format!("the profile does not run: {why}"));
        }
    }
    let answer = api.raw("profiles.get", json!({"profile": id})).await;
    answer.map_err(|problem| problem.to_string())
}
