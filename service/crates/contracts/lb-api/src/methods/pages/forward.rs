//! `pages.forward`.

use super::navigation::{HistoryParams, NavigationResult};

lb_rpc::method!(
    /// Goes one step forward in the page's history.
    PagesForward, "pages.forward", HistoryParams => NavigationResult
);
