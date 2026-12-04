//! Why geo values could not be found.

use std::fmt;

/// A geo failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GeoError {
    /// No IP service answered through the route.
    NoExit(String),
    /// The GeoIP database could not be read.
    Database(String),
    /// The GeoIP database could not be downloaded.
    Download(String),
    /// The database does not know the exit IP's country.
    Unknown(String),
}

impl fmt::Display for GeoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoExit(why) => write!(f, "the exit IP could not be learned: {why}"),
            Self::Database(why) => write!(f, "GeoIP database: {why}"),
            Self::Download(why) => write!(f, "GeoIP database download: {why}"),
            Self::Unknown(ip) => write!(f, "the GeoIP database does not know {ip}"),
        }
    }
}

impl std::error::Error for GeoError {}

/// A result of this crate.
pub type GeoResult<T> = Result<T, GeoError>;
