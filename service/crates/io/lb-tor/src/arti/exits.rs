//! Exits by country, from the list of relays; written down beside it, so that the list can be shown without a connection.

use std::collections::BTreeMap;
use std::path::Path;

use lb_api::methods::tor::countries::{TorCountry, TorCountryList};
use lb_profile_schema::Timestamp;
use lb_profile_schema::locale::CountryCode;
use tor_geoip::HasCountryCode;
use tor_netdir::{NetDir, Relay, Timeliness};

use super::Client;

const FILE: &str = "exits.json";

fn lets_through(relay: &Relay<'_>, ports: &[u16]) -> bool {
    let relay = relay.low_level_details();
    let every = |ports: &[u16]| {
        ports
            .iter()
            .all(|port| relay.supports_exit_port_ipv4(*port))
    };
    relay.is_flagged_exit() && every(ports)
}

fn country_of(relay: &Relay<'_>) -> Option<CountryCode> {
    Some(CountryCode(relay.country_code()?.to_string()))
}

/// Whether a relay in `country` (anywhere without one) lets all of `ports` through.
pub(super) fn has_exit(relays: &NetDir, country: Option<&CountryCode>, ports: &[u16]) -> bool {
    relays.relays().any(|relay| {
        country.is_none_or(|country| country_of(&relay).as_ref() == Some(country))
            && lets_through(&relay, ports)
    })
}

/// Counts the exits of the client's list of relays and writes them into `folder`. The list is a help for choosing: a
/// problem is no reason not to go on.
pub(super) fn write_down(client: &Client, folder: &Path) {
    let relays = client
        .dirmgr()
        .ok()
        .and_then(|directory| directory.netdir(Timeliness::Unchecked).ok());
    let Some(relays) = relays else { return };
    let list = TorCountryList {
        as_of: Timestamp(relays.lifetime().valid_after().into()),
        countries: counted(&relays),
    };
    let text = serde_json::to_vec_pretty(&list).unwrap_or_default();
    if let Err(problem) = std::fs::write(folder.join(FILE), text) {
        tracing::debug!(%problem, "the exits were not written down");
    }
}

fn counted(relays: &NetDir) -> Vec<TorCountry> {
    let mut counts = BTreeMap::<CountryCode, u32>::new();
    for relay in relays.relays().filter(|relay| lets_through(relay, &[443])) {
        if let Some(country) = country_of(&relay) {
            *counts.entry(country).or_default() += 1;
        }
    }
    let mut countries: Vec<TorCountry> = counts
        .into_iter()
        .map(|(country, exits)| TorCountry { country, exits })
        .collect();
    countries.sort_by_key(|entry| std::cmp::Reverse(entry.exits));
    countries
}

/// What was written down last.
pub(super) fn written_down(folder: &Path) -> Option<TorCountryList> {
    let text = std::fs::read(folder.join(FILE)).ok()?;
    serde_json::from_slice(&text).ok()
}
