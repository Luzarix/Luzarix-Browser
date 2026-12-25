//! The time zone of a place, under the name Chrome on Windows gives it.
//!
//! Windows has time zones of its own, and Chrome turns the one of the computer into one IANA name per country: a
//! computer in Büsingen says `Europe/Berlin`, one in Kolkata `Asia/Calcutta`. A site that compares the zone with the
//! address must find the clock of that place, and a name real computers there have. The tables are made by
//! `tools/geo/make_zone_tables.py`: the names from ICU, the places from the cities of GeoNames.

use lb_profile_schema::locale::{CountryCode, TimeZoneName};

/// `country, name, every zone it stands for`; the zone of most people of a country comes first.
const ZONES: &str = include_str!("../data/zones.txt");
/// `country, name, cities` of the countries with several zones; hundredths of a degree.
const CITIES: &str = include_str!("../data/cities.txt");

/// The rows of a country in one of the tables: the name and the third column.
fn rows<'a>(table: &'a str, country: &'a CountryCode) -> impl Iterator<Item = (&'a str, &'a str)> {
    table.lines().filter_map(move |line| {
        line.strip_prefix(country.0.as_str())?
            .strip_prefix('\t')?
            .split_once('\t')
    })
}

/// The name of `zone`, any IANA name, on a computer in `country`.
fn shown<'a>(country: &'a CountryCode, zone: &str) -> Option<&'a str> {
    rows(ZONES, country)
        .find(|(_, zones)| zones.split(' ').any(|known| known == zone))
        .map(|(name, _)| name)
}

/// `lat,lon` in hundredths of a degree → degrees.
fn place(text: &str) -> Option<(f64, f64)> {
    let (latitude, longitude) = text.split_once(',')?;
    let degrees = |part: &str| part.parse::<i32>().ok().map(|n| f64::from(n) / 100.0);
    Some((degrees(latitude)?, degrees(longitude)?))
}

/// A rough distance for comparing places near each other, in degrees.
fn distance(from: (f64, f64), to: (f64, f64)) -> f64 {
    let around = (to.1 - from.1 + 540.0).rem_euclid(360.0) - 180.0;
    let east = around * ((from.0 + to.0) / 2.0).to_radians().cos();
    east.hypot(to.0 - from.0)
}

/// The zone of the city of `country` nearest to `position`; None for a country with one zone.
fn nearest(country: &CountryCode, position: (f64, f64)) -> Option<&str> {
    rows(CITIES, country)
        .flat_map(|(name, cities)| {
            cities
                .split(' ')
                .filter_map(place)
                .map(move |city| (name, distance(position, city)))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(name, _)| name)
}

/// The time zone for a position (latitude, longitude) in `country`: the one the GeoIP database names, else that of the
/// nearest city, else the zone of most people of the country, else UTC.
pub fn timezone(
    country: &CountryCode,
    database_zone: Option<&str>,
    position: Option<(f64, f64)>,
) -> TimeZoneName {
    let found = database_zone
        .map(|zone| shown(country, zone).unwrap_or(zone))
        .or_else(|| nearest(country, position?))
        .or_else(|| rows(ZONES, country).next().map(|(name, _)| name));
    TimeZoneName(found.unwrap_or("UTC").into())
}
