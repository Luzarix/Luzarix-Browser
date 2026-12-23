//! The readable text of a page: what a person reads on it, line by line, uncut.
//!
//! ```text
//! page "Sign in — Example" https://example.com/login rev 7
//! Welcome back
//! Forgot your password? Reset it.
//! frame f1 https://ads.example/slot cross-origin
//! Shoes for everyone
//! ```
//!
//! Made of the text runs of scope `text`. A sentence with a link or a bold word in it is several runs; runs that
//! stand next to each other on the page share a line.

use crate::frame::Frame;
use crate::geometry::Rect;
use crate::node::Node;
use crate::page::PageModel;
use crate::text_form::{frame_line, in_frame, page_line};

/// The readable text of a page model of scope `text`.
pub fn format(model: &PageModel) -> String {
    let mut out = page_line(model);
    for frame in &model.frames {
        let text = frame_text(model, frame);
        if frame.index != 0 && !text.is_empty() {
            out.push_str(&frame_line(frame));
        }
        out.push_str(&text);
    }
    if model.truncated {
        out.push_str("truncated\n");
    }
    out
}

fn frame_text(model: &PageModel, frame: &Frame) -> String {
    let mut out = String::new();
    let mut before: Option<(&str, Option<Rect>)> = None;
    for node in model.nodes.iter().filter(|n| in_frame(n, frame.index)) {
        let Some(text) = node.text.as_deref().filter(|text| !text.is_empty()) else {
            continue;
        };
        let place = page_box(node);
        if let Some((last, last_place)) = before {
            let same_line = matches!((last_place, place), (Some(a), Some(b)) if adjacent(a, b));
            if !same_line {
                out.push('\n');
            } else if spaced(last, text) {
                out.push(' ');
            }
        }
        out.push_str(text);
        before = Some((text, place));
    }
    if !out.is_empty() {
        out.push('\n');
    }
    out
}

fn page_box(node: &Node) -> Option<Rect> {
    node.geometry.as_ref().map(|geometry| geometry.page)
}

/// `next` goes on where `last` ends: they share at least half of the lower one's height, and the gap between them is
/// no wider than a line is high (columns and table cells stand further apart).
fn adjacent(last: Rect, next: Rect) -> bool {
    let line = last.height.min(next.height);
    let shared = (last.y + last.height).min(next.y + next.height) - last.y.max(next.y);
    line > 0.0 && shared >= line / 2.0 && next.x - (last.x + last.width) <= line
}

/// Runs carry no spaces at their ends: a space goes between words, none around punctuation that clings to one.
fn spaced(last: &str, next: &str) -> bool {
    let clings_left = next.starts_with(|c: char| ".,;:!?)]}»”’…%".contains(c));
    let clings_right = last.ends_with(|c: char| "([{«“‘".contains(c));
    !clings_left && !clings_right
}
