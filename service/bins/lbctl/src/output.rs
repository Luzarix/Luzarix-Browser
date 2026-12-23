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
