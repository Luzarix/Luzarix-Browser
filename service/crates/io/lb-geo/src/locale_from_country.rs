//! Languages and time zone of a country: the language its people's computers are most often set to (the same table
//! the generator chooses font and voice sets by), then its base language and English, as Chrome lists them.

use lb_profile_schema::locale::{CountryCode, LanguageList, LanguageTag, TimeZoneName};

use crate::zones::zone_for;

/// `navigator.languages` for a computer in `country`: e.g. `de-DE, de, en-US, en`; `en-US, en` for English ones.
pub fn languages(country: &CountryCode) -> LanguageList {
    let primary = lb_generator::steps::locale::language(Some(country));
    let base = primary.split('-').next().unwrap_or(primary);
    let mut tags = vec![primary.to_string()];
    if base != primary {
        tags.push(base.to_string());
    }
    if base != "en" {
        tags.push("en-US".into());
        tags.push("en".into());
    }
    LanguageList(tags.into_iter().map(LanguageTag).collect())
}

/// The time zone for a position in `country`: the GeoIP database's own zone when it names one, else the nearest zone
/// of the country, else UTC.
pub fn timezone(
    country: &CountryCode,
    database_zone: Option<&str>,
    position: Option<(f64, f64)>,
) -> TimeZoneName {
    database_zone
        .map(|zone| TimeZoneName(zone.to_string()))
        .or_else(|| zone_for(country, position))
        .unwrap_or_else(|| TimeZoneName("UTC".into()))
}
