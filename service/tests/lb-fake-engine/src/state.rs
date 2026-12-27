//! What the fake engine keeps in memory.

use std::collections::BTreeMap;

use lb_api::methods::cookies::cookie::Cookie;
use lb_api::methods::pages::info::PageInfo;
use lb_api::methods::storage::clear::StorageType;
use lb_profile_schema::ProfileId;
use serde_json::Value;

/// A browser context (one profile).
#[derive(Debug, Default)]
pub struct Context {
    /// Open pages; the active one is marked.
    pub pages: Vec<PageInfo>,
    /// Number for the next page id.
    pub next_page: u32,
    /// Cookies.
    pub cookies: Vec<Cookie>,
    /// The profile's `user-data` folder.
    pub user_data: std::path::PathBuf,
    /// Its databases were compacted.
    pub compacted: bool,
    /// Kinds of storage present, by origin.
    pub storage: BTreeMap<String, Vec<StorageType>>,
    /// Clipboard text.
    pub clipboard: Option<String>,
    /// Input events received (for `fake:inputs`).
    pub inputs: Vec<Value>,
    /// What the active page shows after the input it got.
    pub view: crate::page_view::PageView,
    /// Open frame deliveries, each writing its ring.
    pub frames: Vec<crate::frames::FrameSource>,
    /// Number for the next frame delivery id.
    pub next_frames: u32,
    /// Extensions.
    pub extensions: crate::extensions::Extensions,
    /// `network.request` events asked for (`network.log.subscribe`).
    pub network_log: bool,
}

/// The whole engine.
#[derive(Debug, Default)]
pub struct Engine {
    /// Contexts by profile.
    pub contexts: BTreeMap<ProfileId, Context>,
    /// Log levels by category.
    pub log_levels: BTreeMap<String, String>,
    /// Open DevTools connections with the parts of an unfinished command.
    pub cdp: BTreeMap<String, String>,
    /// Set by `host.shutdown`.
    pub shutting_down: bool,
}

impl Engine {
    /// The context of a profile id given as text.
    pub fn context(&mut self, profile: &str) -> Option<&mut Context> {
        let id = ProfileId(profile.parse().ok()?);
        self.contexts.get_mut(&id)
    }

    /// A page whose address holds `fake:slow-close` makes closing its context take long.
    pub fn closes_slowly(&self) -> bool {
        let mut pages = self.contexts.values().flat_map(|context| &context.pages);
        pages.any(|page| page.url.contains("fake:slow-close"))
    }
}
