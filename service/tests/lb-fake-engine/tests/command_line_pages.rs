//! The page-level commands of `lbctl` (WU-B4-08, WU-B5-06) against a real `lbd` running fake-engine hosts: pages,
//! input, clipboard, frames, streams, dialogs, downloads, permissions, tracer and element, each command one API call;
//! commands with nothing to act on fail with the service's message.

mod support;

use serde_json::json;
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
    let (mut watching, frames) = env.lbctl_staying(&["frames", "open", "Web", "--fps", "15"]);
    let id = frames["frames"]
        .as_str()
        .expect("a frame delivery")
        .to_string();
    env.lbctl(&["frames", "close", "Web", &id]);
    watching.kill().expect("it was still there");
    watching.wait().expect("ended");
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

#[test]
fn tracer_and_elements_over_the_command_line() {
    let env = running("tracer");
    env.lbctl(&["pages", "navigate", "Web", "https://example.com/login"]);
    let model = env.lbctl(&["tracer", "snapshot", "Web"]);
    assert_eq!(model["model"]["schema"], "lbt/1", "{model}");
    let text = env.lbctl(&["tracer", "snapshot", "Web", "--text"]);
    assert!(
        text["text"]
            .as_str()
            .is_some_and(|t| t.starts_with("page ")),
        "{text}"
    );
    let found = env.lbctl(&[
        "tracer", "query", "Web", "--role", "textbox", "--name", "email",
    ]);
    assert_eq!(found["nodes"][0]["ref"], "f0:n5", "{found}");
    assert_eq!(
        env.lbctl(&["tracer", "at", "Web", "700", "450"])["node"]["ref"],
        "f0:n10"
    );
    let diff = env.lbctl(&["tracer", "diff", "Web", "7"])["diff"].clone();
    assert_eq!((&diff["reset"], &diff["to"]), (&json!(false), &json!(7)));
    let unknown = env.lbctl(&["tracer", "diff", "Web", "3"])["diff"].clone();
    assert_eq!(unknown["reset"], true, "nobody was given revision 3");
    elements_over_the_command_line(&env);
    env.lbctl(&["profiles", "stop", "Web"]);
    env.lbctl(&["service", "shutdown"]);
}

/// `lbctl element ...` on the recorded login and order forms.
fn elements_over_the_command_line(env: &Environment) {
    env.lbctl(&["element", "click", "Web", "f0:n10"]);
    env.lbctl(&[
        "element",
        "type",
        "Web",
        "--css",
        "#email",
        "--input",
        "ann@example.com",
    ]);
    let shot = env.data.join("element.png");
    env.lbctl(&[
        "element",
        "screenshot",
        "Web",
        "--text",
        "Sign in",
        "--file",
        &shot.to_string_lossy(),
    ]);
    assert!(shot.exists(), "the element's image is in the file");
    fails(env, &["element", "hover", "Web", "f0:n999"], "no element");
    env.lbctl(&["pages", "navigate", "Web", "https://shop.example/order"]);
    let choice = ["element", "select", "Web", "f0:n3", "--value", "Germany"];
    assert_eq!(env.lbctl(&choice)["selected"][0], "de");
}
