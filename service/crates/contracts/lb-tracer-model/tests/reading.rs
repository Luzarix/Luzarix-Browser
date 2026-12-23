//! Rules of the readable text.

use lb_tracer_model::PageModel;
use lb_tracer_model::reading::format;
use serde_json::{Value, json};

/// A text run of frame `frame` with its box on the page.
fn run(frame: u32, number: u32, text: &str, place: [f64; 4]) -> Value {
    let [x, y, width, height] = place;
    let place = json!({ "x": x, "y": y, "width": width, "height": height });
    json!({ "ref": format!("f{frame}:n{number}"), "role": "text", "text": text,
            "geometry": { "viewport": place, "page": place, "visible_ratio": 1.0 } })
}

fn page(nodes: Vec<Value>, truncated: bool) -> PageModel {
    serde_json::from_value(json!({
        "schema": "lbt/1", "url": "https://a.example/", "title": "A", "revision": 1,
        "viewport": { "width": 800, "height": 600, "dpr": 1 },
        "scroll": { "x": 0, "y": 0, "width": 800, "height": 600 },
        "frames": [
            { "index": 0, "url": "https://a.example/", "origin": "https://a.example" },
            { "index": 1, "parent": 0, "url": "https://b.example/", "origin": "https://b.example", "cross_origin": true }
        ],
        "nodes": nodes, "truncated": truncated
    }))
    .expect("a page model")
}

const HEAD: &str = "page \"A\" https://a.example/ rev 1\n";

#[test]
fn a_sentence_of_several_runs_is_one_line() {
    let nodes = vec![
        run(0, 1, "Forgot it?", [0.0, 0.0, 70.0, 18.0]),
        run(0, 2, "Reset it", [74.0, 0.0, 50.0, 18.0]),
        run(0, 3, ", please", [124.0, 0.0, 50.0, 18.0]),
        run(0, 4, "Next line", [0.0, 20.0, 60.0, 18.0]),
    ];
    assert_eq!(
        format(&page(nodes, false)),
        format!("{HEAD}Forgot it? Reset it, please\nNext line\n")
    );
}

#[test]
fn columns_stay_apart() {
    let nodes = vec![
        run(0, 1, "Left column", [0.0, 0.0, 300.0, 200.0]),
        run(0, 2, "Right column", [340.0, 0.0, 300.0, 20.0]),
    ];
    assert_eq!(
        format(&page(nodes, false)),
        format!("{HEAD}Left column\nRight column\n")
    );
}

#[test]
fn text_is_whole_and_frames_and_cuts_are_named() {
    let long = "word ".repeat(400).trim_end().to_string();
    let nodes = vec![
        run(0, 1, &long, [0.0, 0.0, 700.0, 300.0]),
        run(1, 1, "Inside", [0.0, 400.0, 60.0, 18.0]),
    ];
    assert_eq!(
        format(&page(nodes, true)),
        format!("{HEAD}{long}\nframe f1 https://b.example/ cross-origin\nInside\ntruncated\n")
    );
}

#[test]
fn a_run_without_a_box_has_its_own_line_and_an_empty_page_only_its_header() {
    let bare = |number: u32| json!({ "ref": format!("f0:n{number}"), "role": "text", "text": "x" });
    assert_eq!(
        format(&page(vec![bare(1), bare(2)], false)),
        format!("{HEAD}x\nx\n")
    );
    assert_eq!(format(&page(Vec::new(), false)), HEAD);
}
