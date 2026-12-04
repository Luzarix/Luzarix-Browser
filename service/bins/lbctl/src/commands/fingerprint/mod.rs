//! `lbctl fingerprint ...`: one file per command.

mod catalog;
mod generate;
mod validate;

use clap::Subcommand;
use serde_json::Value;

/// Fingerprint commands.
#[derive(Debug, Subcommand)]
pub(crate) enum FingerprintCommand {
    /// Generate a device model (not saved).
    Generate(generate::GenerateArgs),
    /// Check a device model file (`lbp/1` device).
    Validate(validate::ValidateArgs),
    /// The GPU, font and voice sets a profile can pin.
    Catalog(catalog::CatalogArgs),
}

impl FingerprintCommand {
    /// The API method and params.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        match self {
            FingerprintCommand::Generate(args) => args.request(),
            FingerprintCommand::Validate(args) => args.request(),
            FingerprintCommand::Catalog(args) => args.request(),
        }
    }
}
