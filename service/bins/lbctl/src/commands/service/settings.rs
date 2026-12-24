//! `lbctl service settings` → `service.settings.get`; with `--set FILE` → `service.settings.set`.

use clap::Args;
use serde_json::{Value, json};

/// The settings of the service.
#[derive(Debug, Args)]
pub(crate) struct SettingsArgs {
    /// Replace them all with the JSON in this file (`-`: standard input), as this command prints them.
    #[arg(long, value_name = "FILE")]
    pub(crate) set: Option<String>,
}

impl SettingsArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        let Some(file) = &self.set else {
            return ("service.settings.get", json!({}));
        };
        let settings = read(file).unwrap_or_else(|problem| {
            eprintln!("lbctl: cannot read the settings from {file}: {problem}");
            std::process::exit(2);
        });
        ("service.settings.set", json!({ "settings": settings }))
    }
}

fn read(file: &str) -> std::io::Result<Value> {
    let text = match file {
        "-" => std::io::read_to_string(std::io::stdin())?,
        path => std::fs::read_to_string(path)?,
    };
    // Some editors and shells put a byte order mark first.
    Ok(serde_json::from_str(text.trim_start_matches('\u{feff}'))?)
}
