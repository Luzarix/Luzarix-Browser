//! `lbctl tracer query` → `tracer.query`.

use clap::Args;
use serde_json::{Value, json};

use crate::commands::locator::QueryArgs;
use crate::commands::without_nulls;

/// Nodes a query finds.
#[derive(Debug, Args)]
pub(crate) struct QueryCommandArgs {
    /// Profile id or name.
    pub(crate) profile: String,
    #[command(flatten)]
    pub(crate) query: QueryArgs,
    /// Largest number of nodes.
    #[arg(long)]
    pub(crate) limit: Option<u32>,
    /// Page id; the active page by default.
    #[arg(long)]
    pub(crate) page: Option<String>,
}

impl QueryCommandArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        let params = json!({
            "profile": self.profile,
            "page": self.page,
            "query": self.query.query(),
            "limit": self.limit,
        });
        ("tracer.query", without_nulls(params))
    }
}
