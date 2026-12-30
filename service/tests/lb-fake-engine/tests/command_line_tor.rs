//! Tor on the command line: profiles made with it, what a wrong choice is told, and the state of the connection. Nothing
//! here connects to Tor: no profile is started.

mod support;

use support::command_line::{Environment, sibling};

/// What `lbctl` says when it refuses.
fn refused(env: &Environment, args: &[&str]) -> String {
    let output = env.run(&sibling("lbctl"), args);
    assert!(!output.status.success(), "lbctl {args:?} went through");
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn profiles_through_tor_over_the_command_line() {
    let env = Environment::new("tor", 30);
    let any = env.lbctl(&["profiles", "create", "Any", "--tor"]);
    assert_eq!(any["profile"]["network"]["tor"], serde_json::json!({}));
    let german = env.lbctl(&["profiles", "create", "Berlin", "--tor-country", "DE"]);
    assert_eq!(german["profile"]["network"]["tor"]["country"], "DE");
    let both = refused(
        &env,
        &["profiles", "create", "Both", "--tor", "--proxy", "home"],
    );
    assert!(both.contains("cannot be used with"), "{both}");
    let list = env.lbctl(&["profiles", "list"]);
    let ways = list["profiles"].as_array().into_iter().flatten();
    let through_tor = ways.filter(|profile| profile["tor"].is_object());
    assert_eq!(through_tor.count(), 2, "{list}");

    let state = env.lbctl(&["tor", "status"]);
    assert_eq!(state["stage"], "off", "nobody needs it");
    let countries = env.lbctl(&["tor", "countries"]);
    let count = countries["countries"].as_array().map_or(0, Vec::len);
    assert!(count > 0, "{countries}");
    let resting = refused(&env, &["profiles", "change-exit", "Berlin"]);
    assert!(resting.contains("running"), "{resting}");
    env.lbctl(&["service", "shutdown"]);
}
