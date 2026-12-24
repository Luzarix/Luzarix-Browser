//! The fields of a profile a user fixed by hand (ADR 0009), as a call gives them.

use lb_api::ErrorKind;
use lb_profile_schema::validation::FieldPath;

use crate::errors::{ApiResult, error};

/// The list as a profile keeps it: field paths only, in order, each once.
pub(super) fn checked(mut locks: Vec<FieldPath>) -> ApiResult<Vec<FieldPath>> {
    if let Some(bad) = locks.iter().find(|path| !path.is_well_formed()) {
        return Err(error(
            ErrorKind::InvalidParams,
            format!("locks: {} is not a field path", bad.0),
        ));
    }
    locks.sort();
    locks.dedup();
    Ok(locks)
}
