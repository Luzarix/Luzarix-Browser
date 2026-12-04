//! Geo values of a route, from its exit IP (plan §6.5): the exit IP by majority vote of several services asked
//! through the route itself ([`exit_ip`]), the place of that IP in a GeoIP database ([`geoip_db`], kept current by
//! [`update`]), and from the place the languages and time zone ([`locale_from_country`], [`zones`]) and a position
//! near it ([`geolocation`]). [`locate`] puts them together; the service pins the result in the profile's state.

#![forbid(unsafe_code)]

pub mod error;
pub mod exit_ip;
pub mod geoip_db;
pub mod geolocation;
pub mod locale_from_country;
pub mod locate;
pub mod update;
pub mod zones;

pub use error::{GeoError, GeoResult};
pub use exit_ip::{DEFAULT_SERVICES, ExitIps, exit_ips};
pub use geoip_db::{GeoIpDb, Place};
pub use locate::{Located, locate};
