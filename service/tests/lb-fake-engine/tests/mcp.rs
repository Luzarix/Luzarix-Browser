//! `lb-mcp` against a real `lbd` running fake-engine hosts: an MCP client (this test) lists the tools and runs a login
//! scenario on the fixture pages — start, open, snapshot, click and type by `ref`, screenshot, stop.

mod support;

use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use serde_json::{Value, json};
use support::command_line::{Environment, sibling};

/// A running `lb-mcp` with its stdio.
struct Mcp {
    child: Child,
    input: ChildStdin,
    output: BufReader<ChildStdout>,
    next_id: u64,
}

impl Mcp {
    fn start(env: &Environment) -> Mcp {
        let mut child = Command::new(sibling("lb-mcp"))
            .envs(env.vars.iter().cloned())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .expect("lb-mcp starts");
        let input = child.stdin.take().expect("stdin");
        let output = BufReader::new(child.stdout.take().expect("stdout"));
        Mcp {
            child,
            input,
            output,
            next_id: 0,
        }
    }

    fn send(&mut self, message: &Value) {
        writeln!(self.input, "{message}").expect("write");
        self.input.flush().expect("flush");
    }

    /// Sends a request and returns the answer with its id.
    fn request(&mut self, method: &str, params: Value) -> Value {
        self.next_id += 1;
        let id = self.next_id;
        self.send(&json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}));
        loop {
            let mut line = String::new();
            assert!(
                self.output.read_line(&mut line).expect("read") > 0,
                "lb-mcp ended"
            );
            let answer: Value = serde_json::from_str(&line).expect("a JSON line");
            if answer["id"] == id {
                return answer;
            }
        }
    }

    /// Calls a tool; returns (is_error, content blocks).
    fn tool(&mut self, name: &str, arguments: Value) -> (bool, Vec<Value>) {
        let answer = self.request("tools/call", json!({"name": name, "arguments": arguments}));
        assert!(answer.get("error").is_none(), "{name}: {answer}");
        let result = &answer["result"];
        (
            result["isError"].as_bool().unwrap_or(true),
            result["content"].as_array().cloned().unwrap_or_default(),
        )
    }

    fn text(&mut self, name: &str, arguments: Value) -> String {
        let (failed, blocks) = self.tool(name, arguments);
        let text = blocks[0]["text"].as_str().unwrap_or_default().to_string();
        assert!(!failed, "{name} failed: {text}");
        text
    }
}

impl Drop for Mcp {
    fn drop(&mut self) {
        let _ = self.child.kill();
    }
}

/// The `ref` of the first node of `role` in a text snapshot (`f0:n3 textbox "Email"`).
fn first_ref(snapshot: &str, role: &str) -> String {
    snapshot
        .lines()
        .find(|line| line.split_whitespace().nth(1) == Some(role))
        .and_then(|line| line.split_whitespace().next())
        .unwrap_or_else(|| panic!("no {role} in the snapshot:\n{snapshot}"))
        .to_string()
}

impl Mcp {
    /// `initialize`, the `initialized` notification and `tools/list`; the names of the tools.
    fn open_session(&mut self) -> Vec<String> {
        let hello = self.request(
            "initialize",
            json!({"protocolVersion": "2025-06-18", "capabilities": {},
            "clientInfo": {"name": "test", "version": "1"}}),
        );
        assert_eq!(hello["result"]["serverInfo"]["name"], "lb-mcp");
        self.send(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"}));
        let listed = self.request("tools/list", json!({}));
        let tools = listed["result"]["tools"].as_array().expect("tools");
        tools
            .iter()
            .filter_map(|tool| tool["name"].as_str().map(str::to_string))
            .collect()
    }

    /// Starts the profile, opens the login page, types an address into its first field and clicks its button.
    fn log_in(&mut self) {
        assert!(self.text("list_profiles", json!({})).contains("Agent"));
        let started = self.text("start_profile", json!({"profile": "Agent"}));
        assert!(started.contains("running"), "{started}");
        let url = "https://example.com/login";
        let opened = self.text("open_page", json!({"profile": "Agent", "url": url}));
        assert!(opened.contains("example.com/login"), "{opened}");
        let snapshot = self.text("page_snapshot", json!({"profile": "Agent"}));
        let (field, button) = (
            first_ref(&snapshot, "textbox"),
            first_ref(&snapshot, "button"),
        );
        let typing = json!({"profile": "Agent", "ref": field, "text": "me@example.com"});
        assert!(self.text("type_text", typing).contains("typed 14"));
        let clicked = self.text("click", json!({"profile": "Agent", "ref": button}));
        assert!(clicked.contains("clicked"), "{clicked}");
    }
}

#[test]
fn an_agent_logs_in_through_the_tools() {
    let env = Environment::new("mcp", 30);
    env.lbctl(&["profiles", "create", "Agent"]);
    let mut mcp = Mcp::start(&env);
    let names = mcp.open_session();
    assert!(names.iter().any(|name| name == "page_snapshot") && names.len() == 10);
    mcp.log_in();
    let (failed, picture) = mcp.tool("screenshot", json!({"profile": "Agent"}));
    assert!(
        !failed && picture[0]["type"] == "image" && picture[0]["mimeType"] == "image/png",
        "{picture:?}"
    );
    // The profile was created by `lbctl`, another client: stopping it takes `force`, and the failure says so.
    let (failed, blocks) = mcp.tool("stop_profile", json!({"profile": "Agent"}));
    let message = blocks[0]["text"].as_str().unwrap_or_default();
    assert!(
        failed && message.starts_with("force_required:"),
        "{message}"
    );
    let stopped = mcp.text("stop_profile", json!({"profile": "Agent", "force": true}));
    assert!(stopped.contains("stopped"), "{stopped}");
    env.lbctl(&["service", "shutdown", "--stop-profiles"]);
}

#[test]
fn a_failing_call_is_a_result_with_the_kind_of_the_error() {
    let env = Environment::new("mcp-errors", 30);
    env.lbctl(&["service", "info"]);
    let mut mcp = Mcp::start(&env);
    let (failed, blocks) = mcp.tool(
        "start_profile",
        json!({"profile": "there-is-no-such-profile"}),
    );
    let text = blocks[0]["text"].as_str().unwrap_or_default();
    assert!(failed && text.starts_with("not_found:"), "{text}");
    let (failed, blocks) = mcp.tool("open_page", json!({"profile": "x"}));
    assert!(
        failed
            && blocks[0]["text"]
                .as_str()
                .unwrap_or_default()
                .contains("`url` is required")
    );
    env.lbctl(&["service", "shutdown", "--stop-profiles"]);
}
