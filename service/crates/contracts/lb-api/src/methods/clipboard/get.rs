//! `clipboard.get`.

use super::content::ClipboardContent;
use crate::common::selectors::ProfileTarget;

lb_rpc::method!(
    /// The profile's clipboard (each offscreen profile has its own; a visible one may share the system's).
    ClipboardGet, "clipboard.get", ProfileTarget => ClipboardContent
);
