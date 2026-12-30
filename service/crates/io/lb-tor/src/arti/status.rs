//! The client's states and errors in this crate's words.

use std::fmt::Display;

use arti_client::ErrorKind;
use arti_client::status::{BlockageKind, BootstrapStatus};
use lb_api::methods::tor::status::TorProblem;

use crate::network::{Progress, Trouble};

/// How far the client is.
pub(super) fn progress(status: &BootstrapStatus) -> Progress {
    let trouble = status.blocked().map(|blockage| Trouble {
        problem: match blockage.kind() {
            BlockageKind::Offline => TorProblem::Offline,
            BlockageKind::Filtering | BlockageKind::CantReachTor => TorProblem::Blocked,
            BlockageKind::ClockSkewed => TorProblem::Clock,
            _ => TorProblem::Other,
        },
        detail: blockage.message().to_string(),
    });
    Progress {
        // From 0 to 100, cut to a whole number.
        percent: (status.as_frac() * 100.0) as u8,
        ready: status.ready_for_traffic(),
        trouble,
    }
}

/// What an error of the client says about the connection.
pub(super) fn trouble(kind: ErrorKind, error: &dyn Display) -> Trouble {
    let problem = match kind {
        ErrorKind::LocalNetworkError => TorProblem::Offline,
        ErrorKind::TorAccessFailed => TorProblem::Blocked,
        ErrorKind::ClockSkew => TorProblem::Clock,
        _ => TorProblem::Other,
    };
    Trouble {
        problem,
        detail: error.to_string(),
    }
}

/// An error that says nothing about the connection.
pub(super) fn other(error: &dyn Display) -> Trouble {
    Trouble {
        problem: TorProblem::Other,
        detail: error.to_string(),
    }
}
