//! `engines.*`: installed engine builds, installs from the release channel or a local build, removal, update checks.

mod cancel_install;
mod check_updates;
mod install;
mod install_state;
mod list;
mod remove;

use std::sync::Arc;

use lb_api::{ErrorKind, ErrorObject};
use lb_engine_store::{UpdateError, UpdateProblem};
use lb_server::MethodTable;

use crate::errors::error;
use crate::service::Service;
use crate::updates::CANCELLED;

pub(super) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    list::register(table, service);
    install::register(table, service);
    install_state::register(table, service);
    cancel_install::register(table, service);
    remove::register(table, service);
    check_updates::register(table, service);
}

/// An engine store error as an API error.
pub(crate) fn from_update(problem: UpdateError) -> ErrorObject {
    let kind = match problem.problem {
        UpdateProblem::NoChannel => ErrorKind::NotSupported,
        UpdateProblem::NotFound => ErrorKind::NotFound,
        UpdateProblem::Network | UpdateProblem::Cancelled => ErrorKind::EngineUnavailable,
        UpdateProblem::Signature | UpdateProblem::Hash | UpdateProblem::Archive => {
            ErrorKind::Incompatible
        }
        UpdateProblem::Io => ErrorKind::InternalError,
    };
    error(kind, problem.message)
}

/// Why an installation failed: the detail says it for a program (`docs/reference/engines.md`).
pub(crate) fn from_install(problem: UpdateError) -> ErrorObject {
    let detail = match problem.problem {
        UpdateProblem::NoChannel => return from_update(problem),
        UpdateProblem::NotFound => "engine_unpublished",
        UpdateProblem::Network => "engine_download",
        UpdateProblem::Cancelled => CANCELLED,
        UpdateProblem::Signature | UpdateProblem::Hash | UpdateProblem::Archive => "engine_damaged",
        UpdateProblem::Io => "engine_storage",
    };
    from_update(problem).with_detail(detail)
}
