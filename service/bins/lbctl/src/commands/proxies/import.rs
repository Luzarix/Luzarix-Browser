//! `lbctl proxies import` → `proxies.import`.

use std::path::PathBuf;

use clap::Args;
use serde_json::{Value, json};

use crate::commands::without_nulls;

/// Import proxies from a text file, one per line (`protocol://user:pass@host:port` or `host:port:user:pass`).
#[derive(Debug, Args)]
pub(crate) struct ImportArgs {
    /// The file (`-` reads standard input).
    pub(crate) file: PathBuf,
    /// Protocol of lines without one.
    #[arg(long)]
    pub(crate) protocol: Option<String>,
    /// Tag of every imported proxy (repeatable).
    #[arg(long = "tag")]
    pub(crate) tags: Vec<String>,
}

impl ImportArgs {
    fn text(&self) -> String {
        let read = if self.file.as_os_str() == "-" {
            std::io::read_to_string(std::io::stdin())
        } else {
            std::fs::read_to_string(&self.file)
        };
        read.unwrap_or_else(|e| {
            eprintln!("{}: {e}", self.file.display());
            std::process::exit(2)
        })
    }

    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        (
            "proxies.import",
            without_nulls(json!({
                "text": self.text(),
                "default_protocol": self.protocol,
                "tags": self.tags,
            })),
        )
    }
}
