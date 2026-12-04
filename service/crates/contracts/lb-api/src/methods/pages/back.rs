//! `pages.back`.

use super::navigation::{HistoryParams, NavigationResult};

lb_rpc::method!(
    /// Goes one step back in the page's history.
    PagesBack, "pages.back", HistoryParams => NavigationResult
);
