//! `tor.countries`.

use lb_profile_schema::Timestamp;
use lb_profile_schema::locale::CountryCode;
use lb_rpc::Empty;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

lb_rpc::method!(
    /// The countries a profile can leave the Tor network in, those with the most exits first. Answers from the list of
    /// the last connection (or the one that came with the program) and connects to nothing.
    TorCountries, "tor.countries", Empty => TorCountryList
);

/// Result of `tor.countries`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TorCountryList {
    /// When Tor's list of relays said so.
    pub as_of: Timestamp,
    /// The countries.
    pub countries: Vec<TorCountry>,
}

/// Exits in one country.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TorCountry {
    /// The country.
    pub country: CountryCode,
    /// Relays there that let web pages through. With one or two a new address may not be had, and the only one may be
    /// gone tomorrow.
    pub exits: u32,
}
