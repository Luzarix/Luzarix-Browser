//! What language a computer and its Chrome speak, by the country they are in.
//!
//! - [`countries`]: the Windows display language and the keyboard most computers of a country have;
//! - [`chrome`]: the interface locale Chrome runs in under a display language, and the languages it then asks sites
//!   for (`navigator.languages`, `Accept-Language`).
//!
//! The generator takes font and voice sets by it, `lb-geo` the languages of an exit, the service the keyboard and
//! the interface locale of a run, the validator what fits a country: one table for all of them.

#![forbid(unsafe_code)]

pub mod chrome;
pub mod countries;

use lb_profile_schema::locale::{CountryCode, LanguageList, LanguageTag};

pub use chrome::interface_locale;
pub use countries::{Computer, computer};

/// `navigator.languages` of Chrome on a computer of `country`: `de-DE, de, en-US, en` in Germany.
pub fn languages_in(country: &CountryCode) -> LanguageList {
    let interface = interface_locale(computer(Some(country)).display);
    let tags = chrome::accept_languages(interface).split(',');
    LanguageList(tags.map(|tag| LanguageTag(tag.to_string())).collect())
}
