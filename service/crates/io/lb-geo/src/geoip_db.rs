//! Reading a GeoIP database in the MaxMind DB format (DB-IP Lite City, or the user's own MaxMind City database):
//! the country, city, position, accuracy and time zone of an address.

use std::fmt;
use std::net::IpAddr;
use std::path::Path;

use lb_profile_schema::locale::CountryCode;
use maxminddb::{Reader, geoip2};

use crate::error::{GeoError, GeoResult};

/// What the database knows about an address.
#[derive(Debug, Clone, PartialEq)]
pub struct Place {
    /// Country (ISO 3166-1 alpha-2).
    pub country: CountryCode,
    /// City name in English.
    pub city: Option<String>,
    /// Position of the city (or the country) centre.
    pub position: Option<(f64, f64)>,
    /// The database's accuracy radius, in kilometres.
    pub accuracy_km: Option<u16>,
    /// IANA time zone, when the database has one.
    pub time_zone: Option<String>,
}

/// An open GeoIP database.
pub struct GeoIpDb {
    reader: Reader<Vec<u8>>,
}

impl fmt::Debug for GeoIpDb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GeoIpDb")
            .field("type", &self.reader.metadata().database_type)
            .field("built", &self.reader.metadata().build_epoch)
            .finish()
    }
}

impl GeoIpDb {
    /// Opens the database file at `path`.
    pub fn open(path: &Path) -> GeoResult<GeoIpDb> {
        let reader = Reader::open_readfile(path)
            .map_err(|e| GeoError::Database(format!("{}: {e}", path.display())))?;
        Ok(GeoIpDb { reader })
    }

    /// A database from its bytes.
    pub fn from_bytes(bytes: Vec<u8>) -> GeoResult<GeoIpDb> {
        let reader = Reader::from_source(bytes).map_err(|e| GeoError::Database(e.to_string()))?;
        Ok(GeoIpDb { reader })
    }

    /// What the database knows about `ip` (nothing without a country).
    pub fn lookup(&self, ip: IpAddr) -> GeoResult<Option<Place>> {
        let found = self
            .reader
            .lookup(ip)
            .map_err(|e| GeoError::Database(e.to_string()))?;
        let Some(city) = found
            .decode::<geoip2::City>()
            .map_err(|e| GeoError::Database(e.to_string()))?
        else {
            return Ok(None);
        };
        let Some(code) = city.country.iso_code else {
            return Ok(None);
        };
        let location = &city.location;
        Ok(Some(Place {
            country: CountryCode(code.to_ascii_uppercase()),
            city: city.city.names.english.map(str::to_string),
            position: location.latitude.zip(location.longitude),
            accuracy_km: location.accuracy_radius,
            time_zone: location.time_zone.map(str::to_string),
        }))
    }
}
