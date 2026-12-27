//! `engines.*`: installed engine builds, installs from the release channel or a local build, removal, update checks.

mod cancel_install;
mod check_updates;
mod install;
mod list;
mod remove;

use std::sync::Arc;

use lb_api::{ErrorKind, ErrorObject};
use lb_engine_store::{UpdateError, UpdateProblem};
use lb_server::MethodTable;

use crate::errors::error;
use crate::service::Service;

pub(super) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    list::register(table, service);
    install::register(table, service);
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
    let refused = error(kind, problem.message);
    if problem.problem == UpdateProblem::Cancelled {
        return refused.with_detail("cancelled");
    }
    refused
}
