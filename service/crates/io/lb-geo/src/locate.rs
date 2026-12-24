//! From the exit addresses to the values the profile pins: the exit (addresses, country, city, UDP), languages,
//! keyboard, time zone and position.

use lb_profile_schema::Seed;
use lb_profile_schema::device::keyboard::KeyboardLayout;
use lb_profile_schema::geolocation::Coordinates;
use lb_profile_schema::locale::{LanguageList, TimeZoneName};
use lb_profile_schema::resolved::Exit;

use crate::error::{GeoError, GeoResult};
use crate::exit_ip::ExitIps;
use crate::geoip_db::GeoIpDb;
use crate::geolocation::position;
use crate::zones::timezone;

/// The values of a route's exit.
#[derive(Debug, Clone, PartialEq)]
pub struct Located {
    /// The exit.
    pub exit: Exit,
    /// `navigator.languages` of the exit's country.
    pub languages: LanguageList,
    /// The keyboard layout of the exit's country.
    pub keyboard: KeyboardLayout,
    /// The time zone of the exit's place.
    pub timezone: TimeZoneName,
    /// A position near the exit's place (none when the database has no coordinates).
    pub geolocation: Option<Coordinates>,
}

/// Locates `exit` in `database`; `udp` says whether the route carries UDP; `seed` is the profile's.
pub fn locate(exit: &ExitIps, database: &GeoIpDb, udp: bool, seed: &Seed) -> GeoResult<Located> {
    let mut place = None;
    for ip in &exit.ips {
        if let Some(found) = database.lookup(*ip)? {
            place = Some(found);
            break;
        }
    }
    let place = place.ok_or_else(|| {
        let ips: Vec<String> = exit.ips.iter().map(ToString::to_string).collect();
        GeoError::Unknown(ips.join(", "))
    })?;
    let geolocation = place
        .position
        .map(|(latitude, longitude)| position(latitude, longitude, place.accuracy_km, seed));
    Ok(Located {
        languages: lb_locale::languages_in(&place.country),
        keyboard: KeyboardLayout(lb_locale::computer(Some(&place.country)).keyboard.into()),
        timezone: timezone(&place.country, place.time_zone.as_deref(), place.position),
        geolocation,
        exit: Exit {
            ips: exit.ips.clone(),
            country: place.country,
            city: place.city,
            udp,
        },
    })
}
