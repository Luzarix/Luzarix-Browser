//! Proxy addresses: `protocol://[user[:password]@]host:port` (user and password percent-encoded where they need it)
//! and the list form `host:port[:user:password]`, taken as written.

use lb_api::methods::proxies::info::ProxyProtocol;

/// A parsed proxy address.
#[derive(Clone, PartialEq, Eq)]
pub struct ProxyAddress {
    /// Protocol.
    pub protocol: ProxyProtocol,
    /// Host name or address (IPv6 without brackets).
    pub host: String,
    /// Port.
    pub port: u16,
    /// User name.
    pub username: Option<String>,
    /// Password.
    pub password: Option<String>,
}

impl std::fmt::Debug for ProxyAddress {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ProxyAddress")
            .field("protocol", &self.protocol)
            .field("host", &self.host)
            .field("port", &self.port)
            .field("username", &self.username)
            .field("password", &self.password.as_ref().map(|_| "<hidden>"))
            .finish()
    }
}

/// The protocol of a scheme name.
pub fn protocol(name: &str) -> Option<ProxyProtocol> {
    Some(match name.to_ascii_lowercase().as_str() {
        "http" => ProxyProtocol::Http,
        "https" => ProxyProtocol::Https,
        "socks4" => ProxyProtocol::Socks4,
        "socks4a" => ProxyProtocol::Socks4a,
        "socks5" | "socks5h" => ProxyProtocol::Socks5,
        _ => return None,
    })
}

/// The scheme name of a protocol.
pub fn scheme(protocol: ProxyProtocol) -> &'static str {
    match protocol {
        ProxyProtocol::Http => "http",
        ProxyProtocol::Https => "https",
        ProxyProtocol::Socks4 => "socks4",
        ProxyProtocol::Socks4a => "socks4a",
        ProxyProtocol::Socks5 => "socks5",
    }
}

fn host_port(text: &str) -> Option<(String, u16)> {
    let (host, port) = if let Some(rest) = text.strip_prefix('[') {
        let (host, tail) = rest.split_once(']')?;
        (host, tail.strip_prefix(':')?)
    } else {
        text.rsplit_once(':')?
    };
    let port: u16 = port.parse().ok().filter(|p| *p != 0)?;
    (!host.is_empty()).then(|| (host.to_string(), port))
}

/// The text with its `%XX` escapes read; as written when they are not escapes of UTF-8 text.
fn unescaped(text: &str) -> String {
    let hex = |byte: Option<&u8>| byte.and_then(|b| char::from(*b).to_digit(16));
    let bytes = text.as_bytes();
    let mut plain = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while let Some(byte) = bytes.get(at) {
        let escape = (*byte == b'%')
            .then(|| Some(hex(bytes.get(at + 1))? * 16 + hex(bytes.get(at + 2))?))
            .flatten()
            .and_then(|value| u8::try_from(value).ok());
        plain.push(escape.unwrap_or(*byte));
        at += if escape.is_some() { 3 } else { 1 };
    }
    String::from_utf8(plain).unwrap_or_else(|_| text.to_string())
}

/// Parses `protocol://[user[:password]@]host:port`.
pub fn parse_url(url: &str) -> Option<ProxyAddress> {
    let (scheme_name, rest) = url.trim().split_once("://")?;
    let (credentials, location) = match rest.rsplit_once('@') {
        Some((credentials, location)) => (Some(credentials), location),
        None => (None, rest),
    };
    let (host, port) = host_port(location.trim_end_matches('/'))?;
    let (username, password) = match credentials {
        Some(text) => match text.split_once(':') {
            Some((user, pass)) => (Some(unescaped(user)), Some(unescaped(pass))),
            None => (Some(unescaped(text)), None),
        },
        None => (None, None),
    };
    Some(ProxyAddress {
        protocol: protocol(scheme_name)?,
        host,
        port,
        username,
        password,
    })
}

/// Parses one line of a list: a URL, or `host:port[:user:password]` with `default` as protocol.
pub fn parse_line(line: &str, default: ProxyProtocol) -> Option<ProxyAddress> {
    parse_line_checked(line, default).ok()
}

/// Like [`parse_line`], with the reason a line is not a proxy.
pub fn parse_line_checked(line: &str, default: ProxyProtocol) -> Result<ProxyAddress, String> {
    let line = line.trim();
    if let Some((scheme_name, _)) = line.split_once("://") {
        if protocol(scheme_name).is_none() {
            return Err(format!("unknown protocol {scheme_name:?}"));
        }
        return parse_url(line).ok_or_else(|| "not protocol://[user:password@]host:port".into());
    }
    let parts: Vec<&str> = line.split(':').collect();
    if !matches!(parts.len(), 2 | 4) {
        return Err("not host:port or host:port:user:password".into());
    }
    if parts[0].is_empty() {
        return Err("no host".into());
    }
    let port: u16 = parts[1]
        .parse()
        .ok()
        .filter(|p| *p != 0)
        .ok_or_else(|| format!("port {:?} is not 1-65535", parts[1]))?;
    let (username, password) = match parts.len() {
        4 => (Some(parts[2].to_string()), Some(parts[3].to_string())),
        _ => (None, None),
    };
    Ok(ProxyAddress {
        protocol: default,
        host: parts[0].to_string(),
        port,
        username,
        password,
    })
}
