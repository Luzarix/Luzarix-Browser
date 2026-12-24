//! What the WebSocket request itself must show: the right path, a `Host` that names this computer and not a name an
//! attacker can point at it (DNS rebinding), and no `Origin` but those of the pages the user allowed.

use std::net::IpAddr;

use tokio_tungstenite::tungstenite::handshake::server::{ErrorResponse, Request, Response};
use tokio_tungstenite::tungstenite::http::StatusCode;
use tokio_tungstenite::tungstenite::http::header::{HOST, HeaderName, ORIGIN};

/// Path of the API.
const PATH: &str = "/";

/// Which requests may become a connection.
#[derive(Debug, Clone, Default)]
pub(crate) struct Doorkeeper {
    /// Origins of the pages that may connect.
    pub(crate) origins: Vec<String>,
    /// Names of this computer besides `localhost`.
    pub(crate) host_names: Vec<String>,
}

impl Doorkeeper {
    /// The answer to a request, or the refusal.
    #[allow(clippy::result_large_err)] // the shape of tungstenite's callback
    pub(crate) fn check(
        &self,
        request: &Request,
        response: Response,
    ) -> Result<Response, ErrorResponse> {
        let refused = if request.uri().path() != PATH {
            Some((StatusCode::NOT_FOUND, "nothing here"))
        } else if !self.names_this_computer(request) {
            Some((StatusCode::MISDIRECTED_REQUEST, "unknown host"))
        } else if !self.may_connect(request) {
            Some((StatusCode::FORBIDDEN, "this page may not connect"))
        } else {
            None
        };
        let Some((status, reason)) = refused else {
            return Ok(response);
        };
        tracing::debug!(%status, reason, "a WebSocket request was refused");
        let mut refusal = ErrorResponse::new(Some(reason.into()));
        *refusal.status_mut() = status;
        Err(refusal)
    }

    /// An address cannot be rebound, a name can: only this computer's own names pass.
    fn names_this_computer(&self, request: &Request) -> bool {
        let Some(Some(host)) = single(request, HOST) else {
            return false;
        };
        let Some(name) = without_port(host) else {
            return false;
        };
        let name = name.strip_suffix('.').unwrap_or(name);
        name.parse::<IpAddr>().is_ok()
            || name.eq_ignore_ascii_case("localhost")
            || self
                .host_names
                .iter()
                .any(|own| own.eq_ignore_ascii_case(name))
    }

    /// Browsers name the page in `Origin`, programs send none.
    fn may_connect(&self, request: &Request) -> bool {
        match single(request, ORIGIN) {
            None => false,
            Some(None) => true,
            Some(Some(origin)) => self
                .origins
                .iter()
                .any(|own| own.eq_ignore_ascii_case(origin)),
        }
    }
}

/// The value of a header that may be there once (`Some(None)`: not there); `None` when it is there twice or no text.
fn single(request: &Request, name: HeaderName) -> Option<Option<&str>> {
    let mut values = request.headers().get_all(name).iter();
    match (values.next(), values.next()) {
        (None, _) => Some(None),
        (Some(value), None) => value.to_str().ok().map(Some),
        _ => None,
    }
}

/// The host of `host[:port]`, an IPv6 address without its brackets.
fn without_port(host: &str) -> Option<&str> {
    if let Some(rest) = host.strip_prefix('[') {
        let (address, port) = rest.split_once(']')?;
        return (port.is_empty() || is_port(port.strip_prefix(':')?)).then_some(address);
    }
    match host.split_once(':') {
        Some((name, port)) => is_port(port).then_some(name),
        None => Some(host),
    }
}

fn is_port(text: &str) -> bool {
    text.parse::<u16>().is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doorkeeper() -> Doorkeeper {
        Doorkeeper {
            origins: vec!["https://panel.example".into()],
            host_names: vec!["workshop".into()],
        }
    }

    fn passes(path: &str, headers: &[(&str, &str)]) -> bool {
        let mut request = Request::builder().uri(path);
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        let request = request.body(()).expect("request");
        doorkeeper().check(&request, Response::new(())).is_ok()
    }

    #[test]
    fn hosts_are_this_computer() {
        let good = [
            "127.0.0.1:9000",
            "192.0.2.7",
            "[::1]:9000",
            "[2001:db8::1]",
            "localhost",
            "LOCALHOST:1",
            "workshop:9000",
            "Workshop.",
        ];
        for host in good {
            assert!(passes("/", &[("Host", host)]), "{host}");
        }
        let bad = [
            "evil.example",
            "evil.example:9000",
            "127.0.0.1.evil.example",
            "localhost.evil.example",
            "",
            "[::1",
            "127.0.0.1:x",
            "workshop.evil.example",
            "127.0.0.1:9000:9000",
        ];
        for host in bad {
            assert!(!passes("/", &[("Host", host)]), "{host}");
        }
        assert!(!passes("/", &[]));
        assert!(!passes(
            "/",
            &[("Host", "127.0.0.1"), ("Host", "evil.example")]
        ));
    }

    #[test]
    fn only_allowed_pages_connect() {
        let host = ("Host", "127.0.0.1:9000");
        assert!(passes("/", &[host]));
        assert!(passes("/", &[host, ("Origin", "https://panel.example")]));
        for origin in [
            "http://panel.example",
            "https://panel.example:8443",
            "https://evil.example",
            "https://panel.example.evil.example",
            "null",
            "",
            "http://127.0.0.1:9000",
        ] {
            assert!(!passes("/", &[host, ("Origin", origin)]), "{origin}");
        }
        assert!(!passes(
            "/",
            &[
                host,
                ("Origin", "https://panel.example"),
                ("Origin", "https://evil.example")
            ]
        ));
        assert!(!passes("/other", &[host]));
    }
}
