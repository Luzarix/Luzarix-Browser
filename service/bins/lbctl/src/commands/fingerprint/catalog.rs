//! `lbctl fingerprint catalog` → `fingerprint.catalog.list`.

use clap::Args;
use serde_json::{Value, json};

use crate::commands::without_nulls;

/// The GPU, font and voice sets a profile can pin.
#[derive(Debug, Args)]
pub(crate) struct CatalogArgs {
    /// Only this kind (`gpu`, `fonts`, `voices`).
    #[arg(long)]
    pub(crate) kind: Option<String>,
    /// Only this OS.
    #[arg(long)]
    pub(crate) os: Option<String>,
}

impl CatalogArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        (
            "fingerprint.catalog.list",
            without_nulls(json!({"kind": self.kind, "os": self.os})),
        )
    }
}
