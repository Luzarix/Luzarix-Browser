//! The page-level commands of `lbctl` (WU-B4-08) against a real `lbd` running fake-engine hosts: pages, input,
//! clipboard, frames, streams, dialogs, downloads and permissions, each command one API call; commands with nothing
//! to act on fail with the service's message.

mod support;

use support::command_line::{Environment, sibling};

/// A running profile `Web` of a fresh service.
fn running(name: &str) -> Environment {
    let env = Environment::new(name, 30);
    env.lbctl(&["profiles", "create", "Web"]);
    env.start_and_wait("Web");
    env
}

/// Runs `lbctl` expecting a failure whose message names `why`.
fn fails(env: &Environment, args: &[&str], why: &str) {
    let output = env.run(&sibling("lbctl"), args);
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success(), "lbctl {args:?} should fail");
    assert!(message.contains(why), "lbctl {args:?}: {message}");
}

#[test]
fn pages_and_input_over_the_command_line() {
    let env = running("pages");
    let url = "https://example.com/login";
    let first = env.lbctl(&["pages", "list", "Web"])["pages"][0]["id"].clone();
    let navigated = env.lbctl(&["pages", "navigate", "Web", url, "--wait", "load"]);
    assert_eq!(navigated["page"]["url"], url, "{navigated}");
    let opened = env.lbctl(&["pages", "open", "Web", url, "--background"]);
    let second = opened["id"].as_str().expect("a new page").to_string();
    for command in ["reload", "back", "forward"] {
        env.lbctl(&["pages", command, "Web"]);
    }
    assert_eq!(
        env.lbctl(&["pages", "resize", "Web", "1280", "800"])["width"],
        1280
    );
    let shot = env.data.join("shot.png");
    env.lbctl(&[
        "pages",
        "screenshot",
        "Web",
        "--file",
        &shot.to_string_lossy(),
    ]);
    assert!(shot.exists(), "the screenshot is in the file");
    assert!(env.lbctl(&["pages", "pdf", "Web"])["data"].is_string());
    env.lbctl(&["input", "click", "Web", "100", "120"]);
    env.lbctl(&["input", "key", "Web", "Enter"]);
    env.lbctl(&["input", "text", "Web", "Hello"]);
    env.lbctl(&["input", "wheel", "Web", "300"]);
    env.lbctl(&["input", "move-to", "Web", "10", "10", "--direct"]);
    env.lbctl(&[
        "pages",
        "activate",
        "Web",
        first.as_str().expect("first page"),
    ]);
    env.lbctl(&["pages", "close", "Web", &second]);
    env.lbctl(&["profiles", "stop", "Web"]);
    env.lbctl(&["service", "shutdown"]);
}

#[test]
fn other_page_groups_over_the_command_line() {
    let env = running("page-groups");
    env.lbctl(&["clipboard", "set", "Web", "copied"]);
    let clipboard = env.lbctl(&["clipboard", "get", "Web"]);
    assert_eq!(clipboard["text"], "copied", "{clipboard}");
    let frames = env.lbctl(&["frames", "open", "Web", "--fps", "15"]);
    let id = frames["frames"]
        .as_str()
        .expect("a frame delivery")
        .to_string();
    env.lbctl(&["frames", "close", "Web", &id]);
    let stream = env.lbctl(&["stream", "start", "Web", "--fps", "15"]);
    assert!(
        stream["url"]
            .as_str()
            .is_some_and(|url| url.starts_with("ws://127.0.0.1:"))
    );
    let stream_id = stream["stream"].as_str().expect("a stream").to_string();
    env.lbctl(&["stream", "stop", "Web", &stream_id]);
    fails(&env, &["dialogs", "answer", "Web", "--accept"], "no dialog");
    let folder = env.data.join("downloads");
    std::fs::create_dir_all(&folder).expect("folder");
    env.lbctl(&["downloads", "set-dir", "Web", &folder.to_string_lossy()]);
    assert!(env.lbctl(&["downloads", "list", "Web"])["downloads"].is_array());
    fails(&env, &["downloads", "cancel", "Web", "d1"], "download");
    let origin = "https://example.com";
    env.lbctl(&[
        "permissions",
        "set",
        "Web",
        origin,
        "geolocation",
        "granted",
    ]);
    env.lbctl(&["profiles", "stop", "Web"]);
    env.lbctl(&["service", "shutdown"]);
}
