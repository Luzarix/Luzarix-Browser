//! `pages.close`.

use lb_rpc::Empty;

use super::info::PageRef;

lb_rpc::method!(
    /// Closes a tab (its `beforeunload` handlers run; a dialog they open is reported as `dialog.opened`).
    PagesClose, "pages.close", PageRef => Empty
);
