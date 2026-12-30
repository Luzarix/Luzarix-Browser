//! `lbctl tor countries` → `tor.countries`.

use clap::Args;
use serde_json::{Value, json};

/// List the countries with exits of the Tor network.
#[derive(Debug, Args)]
pub(crate) struct CountriesArgs {}

impl CountriesArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        ("tor.countries", json!({}))
    }
}
