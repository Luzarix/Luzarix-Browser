//! Printing answers: JSON as is, or a short text form for people.

use serde_json::Value;

fn text(value: &Value) -> &str {
    value.as_str().unwrap_or_default()
}

/// Prints the result of `method`.
pub(crate) fn print(method: &str, result: &Value, json: bool) {
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(result).unwrap_or_default()
        );
        return;
    }
    match method {
        "profiles.list" => profiles(result),
        "proxies.list" => proxies(result),
        "engines.list" => engines(result),
        "folders.list" => folders(result),
        "extensions.list" => extensions(result),
        "extensions.library.list" => packages(result),
        "tor.status" => println!("{}", tor(result)),
        "tor.countries" => tor_countries(result),
        "automation.cdp.enable" => println!("{}", text(&result["ws_url"])),
        _ if result.get("profile").is_some() => {
            let profile = &result["profile"];
            println!(
                "{}  {}  {}",
                text(&profile["id"]),
                text(&result["status"]),
                text(&profile["name"])
            );
        }
        _ => println!(
            "{}",
            serde_json::to_string_pretty(result).unwrap_or_default()
        ),
    }
}

/// Prints an event that is followed: one line, with `--json` the event's params.
pub(crate) fn print_event(name: &str, params: &Value, json: bool) {
    match name {
        _ if json => println!("{params}"),
        "network.request" => println!("{}", request_line(params)),
        _ => println!("{name}  {params}"),
    }
}

/// `start  status or error  method  type  ms  owner  address`; the owner is a page or a worker.
fn request_line(request: &Value) -> String {
    let outcome = match request["status"].as_u64() {
        Some(status) => status.to_string(),
        None => text(&request["error"]).to_string(),
    };
    let worker = &request["worker"];
    let owner = match (request["page"].as_str(), worker["kind"].as_str()) {
        (Some(page), Some(kind)) => format!("{page} {kind} worker {}", text(&worker["url"])),
        (None, Some(kind)) => format!("{kind} worker {}", text(&worker["url"])),
        (page, None) => page.unwrap_or("-").to_string(),
    };
    let cached = if request["from_cache"] == true {
        "cache"
    } else {
        "net"
    };
    format!(
        "{}  {outcome:<4} {:<5} {:<10} {:>6} ms  {cached:<5}  [{owner}]  {}",
        text(&request["started_at"]),
        text(&request["method"]),
        text(&request["resource_type"]),
        request["duration_ms"].as_u64().unwrap_or_default(),
        text(&request["url"]),
    )
}

fn profiles(result: &Value) {
    for profile in result["profiles"].as_array().into_iter().flatten() {
        println!(
            "{}  {:<8}  {}",
            text(&profile["id"]),
            text(&profile["status"]),
            text(&profile["name"])
        );
    }
    println!("{} profiles", result["total"]);
}

/// `ready`, `connecting 40 %`, `failed: blocked (why)`.
fn tor(state: &Value) -> String {
    let stage = text(&state["stage"]);
    let far = match stage {
        "connecting" => format!("{stage} {} %", state["percent"]),
        _ => stage.to_string(),
    };
    match state["problem"].as_str() {
        Some(problem) => format!("{far}: {problem} ({})", text(&state["detail"])),
        None => far,
    }
}

fn tor_countries(result: &Value) {
    for entry in result["countries"].as_array().into_iter().flatten() {
        println!("{}  {:>5} exits", text(&entry["country"]), entry["exits"]);
    }
}

fn folders(result: &Value) {
    for folder in result["folders"].as_array().into_iter().flatten() {
        let color = text(&folder["color"]);
        println!(
            "{:>5}  {color:<6}  {}",
            folder["profiles"],
            text(&folder["name"])
        );
    }
}

fn proxies(result: &Value) {
    for proxy in result["proxies"].as_array().into_iter().flatten() {
        let address = format!(
            "{}://{}:{}",
            text(&proxy["protocol"]),
            text(&proxy["host"]),
            proxy["port"]
        );
        println!("{}  {address}", text(&proxy["id"]));
    }
}

fn engines(result: &Value) {
    let mut reached = 0;
    for engine in result["engines"].as_array().into_iter().flatten() {
        let version = text(&engine["version"]);
        let name = match engine["build"].as_u64() {
            Some(build) => format!("{version}-lb{build}"),
            None => version.to_string(),
        };
        println!(
            "{name:<20}  {:<7}  {} running  {}",
            text(&engine["channel"]),
            engine["running_profiles"],
            reach(engine, reached)
        );
        reached = reached.max(engine["rollout"]["percent"].as_u64().unwrap_or(0));
    }
}

/// Which profiles a release is for, when newer ones have `reached` that share of them.
fn reach(engine: &Value, reached: u64) -> String {
    if engine["withdrawn"].is_object() {
        return format!("withdrawn  {}", text(&engine["withdrawn"]["reason"]));
    }
    let rollout = &engine["rollout"];
    match (rollout["percent"].as_u64(), reached) {
        (None, _) => String::new(),
        (Some(_), 100) => "kept to go back to".to_string(),
        (Some(100), 0) => "all profiles".to_string(),
        (Some(100), _) => "all other profiles".to_string(),
        (Some(percent), _) => {
            let whole = text(&rollout["everybody_at"]);
            format!("{percent} % of the profiles, all of them from {whole}")
        }
    }
}

fn extensions(result: &Value) {
    for extension in result["extensions"].as_array().into_iter().flatten() {
        println!(
            "{}  {:<3}  {} {}",
            text(&extension["id"]),
            if extension["enabled"] == true {
                "on"
            } else {
                "off"
            },
            text(&extension["name"]),
            text(&extension["version"])
        );
    }
}

fn packages(result: &Value) {
    for package in result["packages"].as_array().into_iter().flatten() {
        println!(
            "{}  {} {}",
            text(&package["package"]),
            text(&package["name"]),
            text(&package["version"])
        );
    }
}
