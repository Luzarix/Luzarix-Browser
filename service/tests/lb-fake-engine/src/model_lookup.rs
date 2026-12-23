//! Queries on a recorded page model, as the engine answers them on a live page: text and role queries by the
//! contract's rules (case and extra spaces ignored), CSS and XPath by the node's recorded selectors (a recorded model
//! has no DOM to run them on), hit testing by the recorded viewport rectangles.

use lb_api::common::selectors::ElementLocator;
use lb_tracer_model::PageModel;
use lb_tracer_model::node::Node;
use lb_tracer_model::query::Query;

/// Lowercase, whitespace collapsed.
fn plain(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

fn text_matches(candidate: Option<&str>, wanted: &str, exact: bool) -> bool {
    let (candidate, wanted) = (plain(candidate.unwrap_or_default()), plain(wanted));
    !candidate.is_empty()
        && if exact {
            candidate == wanted
        } else {
            candidate.contains(&wanted)
        }
}

fn matches(node: &Node, query: &Query) -> bool {
    match query {
        Query::Css(css) => css
            .split(", ")
            .any(|one| node.selectors.iter().any(|s| s.value == one)),
        Query::Xpath(xpath) => node.selectors.iter().any(|s| s.value == *xpath),
        Query::Text(text) => {
            text_matches(node.text.as_deref(), &text.text, text.exact)
                || text_matches(node.name.as_deref(), &text.text, text.exact)
        }
        Query::Role(role) => {
            node.role == role.role
                && role
                    .name
                    .as_deref()
                    .is_none_or(|name| text_matches(node.name.as_deref(), name, false))
        }
    }
}

/// The nodes `query` finds, in document order, at most `limit`.
pub fn find<'a>(model: &'a PageModel, query: &Query, limit: usize) -> Vec<&'a Node> {
    model
        .nodes
        .iter()
        .filter(|node| matches(node, query))
        .take(limit)
        .collect()
}

/// The node an element locator names.
pub fn resolve<'a>(model: &'a PageModel, locator: &ElementLocator) -> Option<&'a Node> {
    match locator {
        ElementLocator::Ref(node_ref) => model.nodes.iter().find(|node| node.node_ref == *node_ref),
        ElementLocator::Query(query) => find(model, query, 1).into_iter().next(),
    }
}

/// The topmost node at a viewport point: the smallest recorded rectangle that holds it.
pub fn at_point(model: &PageModel, x: f64, y: f64) -> Option<&Node> {
    model
        .nodes
        .iter()
        .filter_map(|node| node.geometry.as_ref().map(|g| (node, &g.viewport)))
        .filter(|(_, r)| x >= r.x && y >= r.y && x < r.x + r.width && y < r.y + r.height)
        .min_by(|(_, a), (_, b)| (a.width * a.height).total_cmp(&(b.width * b.height)))
        .map(|(node, _)| node)
}
