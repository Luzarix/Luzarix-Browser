//! The page's part of the leak check: a blank tab in the background, its script in an isolated world. Pages the user
//! has open do not notice it, and it leaves nothing in the history.

use std::time::Duration;

use lb_api::common::selectors::{PageId, ProfileSelector};
use lb_api::methods::pages::close::PagesClose;
use lb_api::methods::pages::info::PageRef;
use lb_api::methods::pages::open::{PageOpenParams, PagesOpen};
use lb_api::methods::script::evaluate::{EvaluateParams, ScriptEvaluate, ScriptWorld};
use lb_engine_link::EngineLink;
use lb_profile_schema::ProfileId;

/// The STUN server Chrome's own services and most sites use.
const STUN: &str = "stun:stun.l.google.com:19302";

/// Limit of the script. It ends by itself within 12 s; a computer with much to do was not ready after 20 s (2026-12-29).
const LIMIT: Duration = Duration::from_secs(45);

const SCRIPT: &str = r#"(async () => {
  const wait = (ms) => new Promise((done) => setTimeout(done, ms));
  const asked = fetch("https://NAME/", {mode: "no-cors"}).catch(() => null);
  const found = [];
  if (typeof RTCPeerConnection === "function") {
    const connection = new RTCPeerConnection({iceServers: [{urls: "STUN"}]});
    const gathered = new Promise((done) => {
      connection.onicecandidate = (event) => event.candidate ? found.push(event.candidate.candidate) : done();
    });
    connection.createDataChannel("");
    await connection.setLocalDescription(await connection.createOffer());
    await Promise.race([gathered, wait(8000)]);
    connection.close();
  }
  await Promise.race([asked, wait(4000)]);
  return found;
})()"#;

/// What the tab found: the candidate lines of WebRTC, or why the tab could not be used.
pub(super) type Found = Result<Vec<String>, String>;

/// A host name nobody on this computer can have asked for before (it has no address; the question is the point).
pub(super) fn unasked_name() -> String {
    let id = uuid::Uuid::new_v4().simple().to_string();
    format!("{}.example.com", &id[..16])
}

/// Opens the tab, runs the script and closes the tab again.
pub(super) async fn run(link: &EngineLink, id: &ProfileId, name: &str) -> Found {
    let profile = ProfileSelector(id.0.to_string());
    let open = PageOpenParams {
        profile: profile.clone(),
        url: None,
        background: true,
        wait: Default::default(),
        timeout_ms: None,
    };
    let page = link
        .call::<PagesOpen>(&open)
        .await
        .map_err(|e| e.message)?
        .id;
    let found = script(link, &profile, &page, name).await;
    let _ = link.call::<PagesClose>(&PageRef { profile, page }).await;
    found
}

async fn script(link: &EngineLink, profile: &ProfileSelector, page: &PageId, name: &str) -> Found {
    let params = EvaluateParams {
        profile: profile.clone(),
        page: Some(page.clone()),
        expression: SCRIPT.replace("NAME", name).replace("STUN", STUN),
        world: ScriptWorld::Isolated,
        await_promise: true,
        timeout_ms: Some(LIMIT.as_millis() as u32),
    };
    let result = link
        .call::<ScriptEvaluate>(&params)
        .await
        .map_err(|e| e.message)?;
    if let Some(exception) = result.exception {
        return Err(exception);
    }
    serde_json::from_value(result.value).map_err(|_| "the tab gave no candidates".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_check_asks_for_a_name_of_its_own() {
        let (one, other) = (unasked_name(), unasked_name());
        assert_ne!(one, other);
        assert_eq!(one.len(), 16 + ".example.com".len());
    }

    #[test]
    fn the_script_has_a_place_for_each_value() {
        let text = SCRIPT
            .replace("NAME", "a.example.com")
            .replace("STUN", STUN);
        assert!(text.contains("https://a.example.com/") && text.contains(STUN));
    }
}
