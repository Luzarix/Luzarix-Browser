//! `pages.activate`.

use super::info::{PageInfo, PageRef};

lb_rpc::method!(
    /// Makes a tab the active one.
    PagesActivate, "pages.activate", PageRef => PageInfo
);
