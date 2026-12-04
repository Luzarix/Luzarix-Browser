//! Printing answers: JSON as is, or a short text form for people.

use serde_json::Value;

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
        "profiles.list" => {
            for profile in result["profiles"].as_array().into_iter().flatten() {
                println!(
                    "{}  {:<8}  {}",
                    profile["id"].as_str().unwrap_or_default(),
                    profile["status"].as_str().unwrap_or_default(),
                    profile["name"].as_str().unwrap_or_default()
                );
            }
            println!("{} profiles", result["total"]);
        }
        "proxies.list" => {
            for proxy in result["proxies"].as_array().into_iter().flatten() {
                println!(
                    "{}  {}://{}:{}",
                    proxy["id"].as_str().unwrap_or_default(),
                    proxy["protocol"].as_str().unwrap_or_default(),
                    proxy["host"].as_str().unwrap_or_default(),
                    proxy["port"]
                );
            }
        }
        _ if result.get("profile").is_some() => {
            println!(
                "{}  {}  {}",
                result["profile"]["id"].as_str().unwrap_or_default(),
                result["status"].as_str().unwrap_or_default(),
                result["profile"]["name"].as_str().unwrap_or_default()
            );
        }
        _ => println!(
            "{}",
            serde_json::to_string_pretty(result).unwrap_or_default()
        ),
    }
}
