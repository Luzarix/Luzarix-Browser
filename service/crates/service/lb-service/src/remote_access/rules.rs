//! What the settings of remote access may say.

use std::io;
use std::net::{IpAddr, Ipv4Addr};

use lb_api::methods::service::remote_access::{RemoteAccessError, RemoteAccessProblem};
use lb_api::methods::service::settings::RemoteAccess;

use crate::errors::{ApiResult, invalid};

/// Pages that may be allowed at most.
const MAX_ORIGINS: usize = 32;

/// The address to listen on.
pub(super) fn address(settings: &RemoteAccess) -> IpAddr {
    match settings.address {
        _ if settings.all_interfaces => Ipv4Addr::UNSPECIFIED.into(),
        Some(address) => address,
        None => Ipv4Addr::LOCALHOST.into(),
    }
}

/// Refuses settings that say two things at once or nothing usable.
pub(crate) fn check(settings: &RemoteAccess) -> ApiResult<()> {
    if settings.all_interfaces && settings.address.is_some() {
        let message = "either one address or every address of the computer";
        return Err(invalid("settings.remote_access.address", message));
    }
    if settings.port == Some(0) {
        let message = "a port from 1 to 65535, or none for a free one";
        return Err(invalid("settings.remote_access.port", message));
    }
    if settings.origins.len() > MAX_ORIGINS {
        let message = format!("at most {MAX_ORIGINS} origins");
        return Err(invalid("settings.remote_access.origins", message));
    }
    match settings.origins.iter().find(|origin| !is_origin(origin)) {
        Some(origin) => Err(invalid(
            "settings.remote_access.origins",
            format!("not an origin like https://panel.example: {origin}"),
        )),
        None => Ok(()),
    }
}

/// `http(s)://host[:port]` and nothing more, as browsers write it.
fn is_origin(text: &str) -> bool {
    let host = text
        .strip_prefix("https://")
        .or_else(|| text.strip_prefix("http://"));
    host.is_some_and(|host| {
        !host.is_empty()
            && host.len() <= 255
            && host.chars().all(|c| {
                c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | ':' | '[' | ']')
            })
    })
}

/// Why listening failed.
pub(super) fn explain(problem: &io::Error) -> RemoteAccessError {
    let (reason, message) = match problem.kind() {
        io::ErrorKind::AddrInUse => (
            RemoteAccessProblem::PortInUse,
            "another program uses the port".to_string(),
        ),
        io::ErrorKind::AddrNotAvailable => (
            RemoteAccessProblem::AddressMissing,
            "the computer does not have this address".to_string(),
        ),
        io::ErrorKind::PermissionDenied => (
            RemoteAccessProblem::NotPermitted,
            "the system does not let the service use the port".to_string(),
        ),
        io::ErrorKind::Unsupported => (RemoteAccessProblem::NoTls, problem.to_string()),
        _ => (RemoteAccessProblem::Other, problem.to_string()),
    };
    RemoteAccessError { reason, message }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn origins_are_scheme_host_and_port() {
        for good in [
            "https://panel.example",
            "http://localhost:5173",
            "http://[::1]:80",
        ] {
            assert!(is_origin(good), "{good}");
        }
        for bad in [
            "panel.example",
            "https://",
            "https://panel.example/",
            "https://a b",
            "*",
            "null",
            "file://x",
        ] {
            assert!(!is_origin(bad), "{bad}");
        }
    }

    #[test]
    fn one_address_or_all_and_a_real_port() {
        let base = RemoteAccess::default();
        assert_eq!(address(&base), IpAddr::V4(Ipv4Addr::LOCALHOST));
        let all = RemoteAccess {
            all_interfaces: true,
            ..base.clone()
        };
        assert_eq!(address(&all), IpAddr::V4(Ipv4Addr::UNSPECIFIED));
        assert!(check(&all).is_ok());
        let both = RemoteAccess {
            address: Some(Ipv4Addr::LOCALHOST.into()),
            ..all
        };
        assert!(check(&both).is_err());
        assert!(
            check(&RemoteAccess {
                port: Some(0),
                ..base
            })
            .is_err()
        );
    }
}
