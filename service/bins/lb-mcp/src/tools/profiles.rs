//! `list_profiles`, `start_profile`, `stop_profile`.

use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::{args, definition, schema};
use crate::output::ToolOutput;
use crate::session::Session;

const START_POLL: Duration = Duration::from_millis(250);

pub(crate) fn definitions() -> Vec<Value> {
    vec![
        definition(
            "list_profiles",
            "Lists the browser profiles (name, id, status). Use `search` to filter by name and `status` \
             (`running`, `stopped`, ...) to see what is running.",
            schema(
                json!({"search": {"type": "string", "description": "part of a profile name"},
                       "status": {"type": "string", "description": "only profiles in this state"}}),
                &[],
            ),
        ),
        definition(
            "start_profile",
            "Starts a profile and waits until its browser runs. Pages are opened afterwards with `open_page`.",
            schema(
                json!({"profile": {"type": "string", "description": "profile name or id"},
                       "wait_seconds": {"type": "integer", "description": "how long to wait, default 60"}}),
                &["profile"],
            ),
        ),
        definition(
            "stop_profile",
            "Stops a running profile; its cookies and sessions are saved. A profile that another program              created is stopped only with `force`.",
            schema(
                json!({"profile": {"type": "string", "description": "profile name or id"},
                       "force": {"type": "boolean",
                                 "description": "stop a profile created by another program"}}),
                &["profile"],
            ),
        ),
    ]
}

pub(crate) async fn run(session: &Session, name: &str, arguments: &Value) -> Option<ToolOutput> {
    Some(match name {
        "list_profiles" => list(session, arguments).await,
        "start_profile" => start(session, arguments).await,
        "stop_profile" => stop(session, arguments).await,
        _ => return None,
    })
}

async fn list(session: &Session, arguments: &Value) -> ToolOutput {
    let mut params = json!({"limit": 200});
    for key in ["search", "status"] {
        if let Some(value) = args::optional(arguments, key) {
            params[key] = json!(value);
        }
    }
    match session.call("profiles.list", params).await {
        Ok(result) => ToolOutput::text(profile_table(&result)),
        Err(failure) => ToolOutput::failure(failure.0),
    }
}

/// One line per profile: `name  status  id`, and `through Tor (DE)` for one that goes through it.
fn profile_table(list: &Value) -> String {
    let rows = list["profiles"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    if rows.is_empty() {
        return "no profiles".to_string();
    }
    let lines: Vec<String> = rows
        .iter()
        .map(|row| {
            format!(
                "{}  {}  {}{}",
                row["name"].as_str().unwrap_or("?"),
                row["status"].as_str().unwrap_or("stopped"),
                row["id"].as_str().unwrap_or("?"),
                through_tor(row)
            )
        })
        .collect();
    let total = list["total"].as_u64().unwrap_or(lines.len() as u64);
    format!(
        "{} profile(s) of {total}:\n{}",
        lines.len(),
        lines.join("\n")
    )
}

fn through_tor(row: &Value) -> String {
    let Some(tor) = row["tor"].as_object() else {
        return String::new();
    };
    let exit = tor.get("exit").and_then(Value::as_str);
    match exit.or_else(|| tor.get("country").and_then(Value::as_str)) {
        Some(country) => format!("  through Tor ({country})"),
        None => "  through Tor".to_string(),
    }
}

async fn start(session: &Session, arguments: &Value) -> ToolOutput {
    let profile = match args::required(arguments, "profile") {
        Ok(profile) => profile,
        Err(failure) => return failure,
    };
    let wait = Duration::from_secs(args::number(arguments, "wait_seconds", 60, 1, 600));
    if let Err(failure) = session
        .call("profiles.start", json!({"profile": profile}))
        .await
    {
        return ToolOutput::failure(failure.0);
    }
    let deadline = Instant::now() + wait;
    loop {
        let mut state = "is still starting";
        match session
            .call("profiles.get", json!({"profile": profile}))
            .await
        {
            Ok(info) => match info["status"].as_str() {
                Some("running") => return ToolOutput::text(format!("{profile} is running")),
                Some("crashed" | "stopped") => {
                    let problem = info["error"].as_str().unwrap_or("no reason given");
                    return ToolOutput::failure(format!("{profile} did not start: {problem}"));
                }
                _ if info["waiting_for"] == "tor" => {
                    state = "waits for the connection to the Tor network; it opens by itself";
                }
                _ if info["waiting_for"] == "engine" => {
                    state = "waits for the browser engine, which is being downloaded; it opens by itself";
                }
                _ => {}
            },
            Err(failure) => return ToolOutput::failure(failure.0),
        }
        if Instant::now() >= deadline {
            let waited = wait.as_secs();
            return ToolOutput::failure(format!("{profile} {state} (after {waited} s)"));
        }
        tokio::time::sleep(START_POLL).await;
    }
}

async fn stop(session: &Session, arguments: &Value) -> ToolOutput {
    let profile = match args::required(arguments, "profile") {
        Ok(profile) => profile,
        Err(failure) => return failure,
    };
    let params = json!({"profile": profile, "force": args::flag(arguments, "force")});
    match session.call("profiles.stop", params).await {
        Ok(_) => ToolOutput::text(format!("{profile} is stopped")),
        Err(failure) => ToolOutput::failure(failure.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_has_a_line_per_profile() {
        let list = json!({"profiles": [{"id": "1", "name": "Shop", "status": "running", "tor": {"exit": "DE"}},
            {"id": "2", "name": "Blog"}], "total": 5});
        let text = profile_table(&list);
        assert!(text.starts_with("2 profile(s) of 5:"));
        assert!(
            text.contains("Shop  running  1  through Tor (DE)")
                && text.contains("Blog  stopped  2")
        );
        assert_eq!(profile_table(&json!({"profiles": []})), "no profiles");
    }
}
