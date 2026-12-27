//! Geo values of a route, from its exit IP (plan §6.5): the exit IP by majority vote of several services asked
//! through the route itself ([`exit_ip`]), the place of that IP in a GeoIP database ([`geoip_db`], kept current by
//! [`update`]), and from the place the time zone ([`zones`]), the languages and keyboard (`lb-locale`) and a position
//! near it ([`geolocation`]). [`locate`] puts them together; the service pins the result in the profile's state.
//! [`exit_system`] tells the system of the device the route leaves by, as sites see it.

#![forbid(unsafe_code)]

mod asking;
pub mod error;
pub mod exit_ip;
pub mod exit_system;
pub mod geoip_db;
pub mod geolocation;
pub mod locate;
pub mod update;
pub mod zones;

pub use error::{GeoError, GeoResult};
pub use exit_ip::{DEFAULT_SERVICES, ExitIps, IPV6_SERVICE, Look, exit_ips, exit_ipv6, look};
pub use exit_system::{SYSTEM_SERVICES, exit_system};
pub use geoip_db::{GeoIpDb, Place};
pub use locate::{Located, locate};
