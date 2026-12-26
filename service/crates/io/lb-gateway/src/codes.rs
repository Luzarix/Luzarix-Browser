//! The SOCKS5 reply the engine gets for an upstream failure.

use lb_socks::socks5::ReplyCode;
use lb_upstream::UpstreamError;

/// The reply code of a failure.
pub fn reply_code(error: &UpstreamError) -> ReplyCode {
    match error {
        UpstreamError::Unreachable(_) => ReplyCode::NetworkUnreachable,
        UpstreamError::Timeout(_) => ReplyCode::TtlExpired,
        UpstreamError::Refused(_) => ReplyCode::ConnectionRefused,
        UpstreamError::Resolve(_) | UpstreamError::Unreached(_) => ReplyCode::HostUnreachable,
        UpstreamError::UdpUnsupported | UpstreamError::ResolveUnsupported => {
            ReplyCode::CommandNotSupported
        }
        UpstreamError::Auth(_)
        | UpstreamError::Protocol(_)
        | UpstreamError::Tls(_)
        | UpstreamError::Io(_) => ReplyCode::GeneralFailure,
    }
}
