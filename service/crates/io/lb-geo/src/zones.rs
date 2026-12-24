//! Time zones of a country (IANA `zone.tab`, public domain): the zone whose main city is nearest to a position, or
//! the country's first zone without one.

use std::sync::OnceLock;

use lb_profile_schema::locale::{CountryCode, TimeZoneName};

const TABLE: &str = include_str!("../data/zone.tab");

/// One row: country, latitude, longitude, zone.
#[derive(Debug, Clone, PartialEq)]
pub struct ZoneRow {
    /// ISO 3166 country code.
    pub country: String,
    /// Latitude of the zone's main city.
    pub latitude: f64,
    /// Longitude of the zone's main city.
    pub longitude: f64,
    /// IANA zone name.
    pub zone: String,
}

/// `±DDMM[SS]` or `±DDDMM[SS]` → degrees.
fn degrees(text: &str, degree_digits: usize) -> Option<f64> {
    let sign = match text.as_bytes().first()? {
        b'+' => 1.0,
        b'-' => -1.0,
        _ => return None,
    };
    let digits = &text[1..];
    let whole: f64 = digits.get(..degree_digits)?.parse().ok()?;
    let minutes: f64 = digits.get(degree_digits..degree_digits + 2)?.parse().ok()?;
    let seconds: f64 = digits
        .get(degree_digits + 2..)
        .filter(|s| !s.is_empty())
        .map_or(Some(0.0), |s| s.parse().ok())?;
    Some(sign * (whole + minutes / 60.0 + seconds / 3600.0))
}

fn row(line: &str) -> Option<ZoneRow> {
    let mut columns = line.split('\t');
    let country = columns.next()?.to_string();
    let position = columns.next()?;
    let zone = columns.next()?.to_string();
    let split = position[1..].find(['+', '-'])? + 1;
    let (latitude, longitude) = position.split_at(split);
    Some(ZoneRow {
        country,
        latitude: degrees(latitude, 2)?,
        longitude: degrees(longitude, 3)?,
        zone,
    })
}

/// Every row of the table.
pub fn rows() -> &'static [ZoneRow] {
    static ROWS: OnceLock<Vec<ZoneRow>> = OnceLock::new();
    ROWS.get_or_init(|| {
        TABLE
            .lines()
            .filter(|line| !line.starts_with('#') && !line.trim().is_empty())
            .filter_map(row)
            .collect()
    })
}

/// A rough distance for comparing positions (equirectangular, in degrees).
fn distance(latitude: f64, longitude: f64, row: &ZoneRow) -> f64 {
    let x = (row.longitude - longitude) * ((latitude + row.latitude) / 2.0).to_radians().cos();
    let y = row.latitude - latitude;
    x.hypot(y)
}

/// The zone of `country` nearest to `position` (latitude, longitude), or its first zone.
pub fn zone_for(country: &CountryCode, position: Option<(f64, f64)>) -> Option<TimeZoneName> {
    let candidates = rows().iter().filter(|r| r.country == country.0);
    let chosen = match position {
        Some((latitude, longitude)) => candidates.min_by(|a, b| {
            distance(latitude, longitude, a).total_cmp(&distance(latitude, longitude, b))
        }),
        None => candidates.into_iter().next(),
    }?;
    Some(TimeZoneName(chosen.zone.clone()))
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
