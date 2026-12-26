//! The SOCKS5 reply the engine gets for an upstream failure. The engine makes of it the error a computer's own network
//! has: Chrome acts on that, and a site that asks for reports of failed connections (Network Error Logging) is told it.

use lb_socks::socks5::ReplyCode;
use lb_upstream::UpstreamError;

/// The reply code of a failure.
pub fn reply_code(error: &UpstreamError) -> ReplyCode {
    match error {
        // The way out does not work: to a page a network that leads nowhere.
        UpstreamError::Unreachable(_) | UpstreamError::Auth(_) | UpstreamError::Tls(_) => {
            ReplyCode::NetworkUnreachable
        }
        UpstreamError::Timeout(_) => ReplyCode::TtlExpired,
        UpstreamError::Refused(_) => ReplyCode::ConnectionRefused,
        UpstreamError::Resolve(_) | UpstreamError::Unreached(_) => ReplyCode::HostUnreachable,
        UpstreamError::UdpUnsupported | UpstreamError::ResolveUnsupported => {
            ReplyCode::CommandNotSupported
        }
        UpstreamError::Protocol(_) | UpstreamError::Io(_) => ReplyCode::GeneralFailure,
    }
}
