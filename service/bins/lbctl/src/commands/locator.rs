//! How a command names nodes of a page model: a query (`--css`, `--xpath`, `--text`, `--role` with `--name`), or for
//! element commands also a node reference.

use clap::Args;
use serde_json::{Value, json};

/// A page model query.
#[derive(Debug, Args)]
pub(crate) struct QueryArgs {
    /// CSS selector (searched in every frame and shadow tree).
    #[arg(long, conflicts_with_all = ["xpath", "text", "role"])]
    pub(crate) css: Option<String>,
    /// XPath.
    #[arg(long, conflicts_with_all = ["text", "role"])]
    pub(crate) xpath: Option<String>,
    /// Text or accessible name that contains this text.
    #[arg(long, conflicts_with = "role")]
    pub(crate) text: Option<String>,
    /// With `--text`: the whole text equals it.
    #[arg(long, requires = "text")]
    pub(crate) exact: bool,
    /// ARIA role (`button`, `link`, `textbox`, …).
    #[arg(long)]
    pub(crate) role: Option<String>,
    /// With `--role`: the accessible name contains this text.
    #[arg(long, requires = "role")]
    pub(crate) name: Option<String>,
}

impl QueryArgs {
    /// The query object of the API; null when no query was given.
    pub(crate) fn query(&self) -> Value {
        if let Some(css) = &self.css {
            json!({"css": css})
        } else if let Some(xpath) = &self.xpath {
            json!({"xpath": xpath})
        } else if let Some(text) = &self.text {
            json!({"text": {"text": text, "exact": self.exact}})
        } else if let Some(role) = &self.role {
            json!({"role": {"role": role, "name": self.name}})
        } else {
            Value::Null
        }
    }
}

/// An element of a page: a node reference or the first node of a query.
#[derive(Debug, Args)]
pub(crate) struct ElementArgs {
    /// Profile id or name.
    pub(crate) profile: String,
    /// Node reference from the page model (`f0:n12`); or name the element with a query option.
    pub(crate) node: Option<String>,
    #[command(flatten)]
    pub(crate) query: QueryArgs,
    /// Page id; the active page by default.
    #[arg(long)]
    pub(crate) page: Option<String>,
}

impl ElementArgs {
    /// `profile`, `page` and `element` of an element call.
    pub(crate) fn target(&self) -> Value {
        let element = match &self.node {
            Some(node) => json!({"ref": node}),
            None => json!({"query": self.query.query()}),
        };
        json!({"profile": self.profile, "page": self.page, "element": element})
    }
}
