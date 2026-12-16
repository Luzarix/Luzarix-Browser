//! Bulk actions under way (`service/operations.rs`).

use tauri::State;

use crate::service::operations::Operations;

/// Cancels a bulk action: profiles not begun yet are skipped; `false` when it already ended.
#[tauri::command(rename_all = "snake_case")]
pub fn bulk_cancel(operations: State<'_, Operations>, operation: String) -> bool {
    operations.cancel(&operation)
}
