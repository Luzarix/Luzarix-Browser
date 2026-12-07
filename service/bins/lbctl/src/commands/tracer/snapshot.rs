//! `lbctl tracer snapshot` → `tracer.snapshot`.

use clap::Args;
use serde_json::{Value, json};

use crate::commands::without_nulls;

/// The page model.
#[derive(Debug, Args)]
pub(crate) struct SnapshotArgs {
    /// Profile id or name.
    pub(crate) profile: String,
    /// What the model holds (`interactive`, `full`, `text`).
    #[arg(long)]
    pub(crate) scope: Option<String>,
    /// The compact text form instead of JSON.
    #[arg(long)]
    pub(crate) text: bool,
    /// Only the subtree of this node (`f0:n12`).
    #[arg(long)]
    pub(crate) root: Option<String>,
    /// Largest number of nodes.
    #[arg(long)]
    pub(crate) max_nodes: Option<u32>,
    /// Page id; the active page by default.
    #[arg(long)]
    pub(crate) page: Option<String>,
}

impl SnapshotArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        let params = json!({
            "profile": self.profile,
            "page": self.page,
            "scope": self.scope,
            "root": self.root,
            "format": self.text.then_some("text"),
            "max_nodes": self.max_nodes,
        });
        ("tracer.snapshot", without_nulls(params))
    }
}
