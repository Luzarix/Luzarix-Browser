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
        "extensions.list" => extensions(result),
        "extensions.library.list" => packages(result),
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
    for engine in result["engines"].as_array().into_iter().flatten() {
        let running = &engine["running_profiles"];
        println!(
            "{}  {:<7}  {running} running",
            text(&engine["version"]),
            text(&engine["channel"])
        );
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
