//! Recorded page models, looked up by URL.

use lb_tracer_model::PageModel;

const PAGES: [&str; 4] = [
    include_str!("../../fixtures/pages/login-form.json"),
    include_str!("../../fixtures/pages/feed-with-iframes.json"),
    include_str!("../../fixtures/pages/shadow-dom.json"),
    include_str!("../../fixtures/pages/order-form.json"),
];

/// The recorded model of `url`, when there is one.
pub fn page_model(url: &str) -> Option<PageModel> {
    PAGES
        .iter()
        .filter_map(|text| serde_json::from_str::<PageModel>(text).ok())
        .find(|model| model.url == url)
}

/// The title of a page: the recorded one, or the URL.
pub fn title(url: &str) -> String {
    page_model(url)
        .map(|model| model.title)
        .unwrap_or_else(|| url.to_string())
}
