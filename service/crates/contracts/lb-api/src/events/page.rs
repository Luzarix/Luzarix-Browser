//! Events of pages.

use lb_profile_schema::ProfileId;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::common::selectors::PageId;
use crate::methods::pages::info::PageInfo;

/// `page.created`: a tab was opened (by a call, a link or a script).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PageCreated {
    /// The profile.
    pub profile: ProfileId,
    /// The page.
    pub page: PageInfo,
}
lb_rpc::event!(PageCreated, "page.created");

/// `page.closed`: a tab was closed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PageClosed {
    /// The profile.
    pub profile: ProfileId,
    /// The page.
    pub page: PageId,
}
lb_rpc::event!(PageClosed, "page.closed");

/// `page.crashed`: a page lost its document because its process ended unexpectedly (a crash, no memory left, a kill from
/// outside). The tab stays open and shows Chrome's crash page until it is reloaded or navigated.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PageCrashed {
    /// The profile.
    pub profile: ProfileId,
    /// The page.
    pub page: PageId,
}
lb_rpc::event!(PageCrashed, "page.crashed");

/// `page.navigated`: the main document of a page changed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PageNavigated {
    /// The profile.
    pub profile: ProfileId,
    /// The page.
    pub page: PageId,
    /// New URL.
    pub url: String,
}
lb_rpc::event!(PageNavigated, "page.navigated");

/// `page.loaded`: a page fired `load`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PageLoaded {
    /// The profile.
    pub profile: ProfileId,
    /// The page.
    pub page: PageId,
    /// URL.
    pub url: String,
}
lb_rpc::event!(PageLoaded, "page.loaded");

/// `page.title`: the title of a page changed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PageTitle {
    /// The profile.
    pub profile: ProfileId,
    /// The page.
    pub page: PageId,
    /// New title.
    pub title: String,
}
lb_rpc::event!(PageTitle, "page.title");

/// `page.cursor`: the pointer's cursor over a page changed (an embedding application draws its own cursor).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PageCursor {
    /// The profile.
    pub profile: ProfileId,
    /// The page.
    pub page: PageId,
    /// CSS name of the cursor (`pointer`, `text`, `default`); `url` for a picture of the page's own.
    pub cursor: String,
}
lb_rpc::event!(PageCursor, "page.cursor");
