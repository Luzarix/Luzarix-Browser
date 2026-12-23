//! The changes between two models of one page.

use lb_tracer_model::compare::between;
use lb_tracer_model::{Node, NodeRef, PageModel};
use serde_json::json;

fn node(name: &str, text: &str) -> serde_json::Value {
    json!({"ref": name, "role": "generic", "tag": "p", "text": text})
}

fn page(revision: u64, frames: &[&str], nodes: &[(&str, &str)]) -> PageModel {
    let frames: Vec<_> = frames
        .iter()
        .enumerate()
        .map(|(index, url)| json!({"index": index, "url": url, "origin": "https://a.example"}))
        .collect();
    let nodes: Vec<_> = nodes.iter().map(|(name, text)| node(name, text)).collect();
    serde_json::from_value(json!({
        "schema": "lbt/1", "url": frames[0]["url"], "title": "Page", "revision": revision,
        "viewport": {"width": 800, "height": 600, "dpr": 1},
        "scroll": {"x": 0, "y": 0, "width": 800, "height": 600},
        "frames": frames, "nodes": nodes,
    }))
    .expect("a model")
}

fn refs(nodes: &[Node]) -> Vec<&str> {
    nodes.iter().map(|node| node.node_ref.0.as_str()).collect()
}

const MAIN: &str = "https://a.example/";

#[test]
fn nothing_changed() {
    let nodes = [("f0:n1", "a"), ("f0:n2", "b")];
    let diff = between(&page(3, &[MAIN], &nodes), &page(4, &[MAIN], &nodes));
    assert_eq!((diff.from, diff.to, diff.reset), (3, 4, false));
    assert!(diff.added.is_empty() && diff.changed.is_empty() && diff.removed.is_empty());
    assert_eq!((diff.url, diff.title), (None, None));
}

#[test]
fn nodes_come_change_and_go() {
    let old = page(
        1,
        &[MAIN],
        &[("f0:n1", "a"), ("f0:n2", "b"), ("f0:n3", "c")],
    );
    let new = page(
        2,
        &["https://a.example/#there"],
        &[("f0:n1", "a"), ("f0:n4", "new"), ("f0:n3", "changed")],
    );
    let diff = between(&old, &new);
    assert_eq!(diff.url.as_deref(), Some("https://a.example/#there"));
    assert_eq!(refs(&diff.added), ["f0:n4"]);
    assert_eq!(refs(&diff.changed), ["f0:n3"]);
    assert_eq!(diff.removed, [NodeRef("f0:n2".into())]);
    assert!(
        diff.frames_added.is_empty(),
        "the main frame stays the main frame"
    );
}

#[test]
fn a_frame_with_another_document_is_another_frame() {
    let nodes = [("f0:n1", "a"), ("f1:n1", "ad")];
    let old = page(1, &[MAIN, "https://ads.example/1"], &nodes);
    let new = page(2, &[MAIN, "https://ads.example/2"], &nodes);
    let diff = between(&old, &new);
    assert_eq!(diff.frames_removed, [1]);
    assert_eq!(diff.frames_added.len(), 1);
    assert_eq!(refs(&diff.added), ["f1:n1"]);
    assert!(diff.removed.is_empty(), "they went with their frame");
}

#[test]
fn a_page_that_changed_all_over_is_read_anew() {
    let names: Vec<String> = (0..300).map(|index| format!("f0:n{index}")).collect();
    let with = |text: &'static str| names.iter().map(|n| (n.as_str(), text)).collect::<Vec<_>>();
    let diff = between(&page(1, &[MAIN], &with("a")), &page(2, &[MAIN], &with("b")));
    assert!(diff.reset);
    assert!(diff.changed.is_empty());
}
