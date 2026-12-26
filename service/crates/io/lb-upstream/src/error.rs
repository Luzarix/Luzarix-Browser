//! Why an upstream connection failed.

use std::fmt;
use std::io;

/// An upstream failure.
#[derive(Debug)]
pub enum UpstreamError {
    /// The proxy server (in direct mode, the target) could not be reached.
    Unreachable(io::Error),
    /// A step took longer than its limit; names the step.
    Timeout(&'static str),
    /// The proxy refused the credentials, or wants some and none were given.
    Auth(String),
    /// The proxy would not connect to the target, or the target refused.
    Refused(String),
    /// The proxy could not reach the target; another try may succeed.
    Unreached(String),
    /// The proxy answered something that is not its protocol.
    Protocol(String),
    /// TLS to the proxy failed.
    Tls(String),
    /// A host name could not be resolved.
    Resolve(String),
    /// The protocol carries no UDP.
    UdpUnsupported,
    /// The way out resolves no names for others (resolution travels with the connection there).
    ResolveUnsupported,
    /// Reading or writing failed.
    Io(io::Error),
}

impl fmt::Display for UpstreamError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreachable(e) => write!(f, "unreachable: {e}"),
            Self::Timeout(step) => write!(f, "timed out: {step}"),
            Self::Auth(why) => write!(f, "proxy authentication failed: {why}"),
            Self::Refused(why) => write!(f, "the proxy refused the connection: {why}"),
            Self::Unreached(why) => write!(f, "the proxy could not reach the target: {why}"),
            Self::Protocol(why) => write!(f, "unexpected proxy answer: {why}"),
            Self::Tls(why) => write!(f, "TLS to the proxy failed: {why}"),
            Self::Resolve(why) => write!(f, "name resolution failed: {why}"),
            Self::UdpUnsupported => write!(f, "this proxy type carries no UDP"),
            Self::ResolveUnsupported => write!(f, "this way out resolves no names for others"),
            Self::Io(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for UpstreamError {}

impl From<io::Error> for UpstreamError {
    fn from(e: io::Error) -> Self {
        if e.kind() == io::ErrorKind::UnexpectedEof {
            Self::Protocol("the proxy closed the connection".into())
        } else {
            Self::Io(e)
        }
    }
}

/// A result of this crate.
pub type UpstreamResult<T> = Result<T, UpstreamError>;
