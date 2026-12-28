//! The compact text form for AI assistants: one line per actionable element.
//!
//! ```text
//! page "Sign in — Example" https://example.com/login rev 7
//! f0:n6 textbox "Email" required value="ann@example.com"
//! f0:n9 button "Sign in"
//! frame f1 https://ads.example/slot cross-origin
//! f1:n2 link "Ad: shoes" offscreen
//! ```
//!
//! A pure formatter: the same model always gives the same text.

use crate::frame::Frame;
use crate::node::Node;
use crate::page::PageModel;
use crate::text_state::state_words;

/// Longest name or value printed; longer ones end with `…`.
pub const MAX_TEXT: usize = 80;

/// The text form of a page model.
pub fn format(model: &PageModel) -> String {
    let mut out = page_line(model);
    for frame in &model.frames {
        let lines: Vec<String> = model
            .nodes
            .iter()
            .filter(|node| in_frame(node, frame.index) && !node.actions.is_empty())
            .map(node_line)
            .collect();
        if frame.index != 0 && !lines.is_empty() {
            out.push_str(&frame_line(frame));
        }
        for line in lines {
            out.push_str(&line);
        }
    }
    if model.truncated {
        out.push_str("truncated\n");
    }
    out
}

/// The first line of a text form.
pub(crate) fn page_line(model: &PageModel) -> String {
    format!(
        "page {} {} rev {}\n",
        quoted(&model.title),
        model.url,
        model.revision
    )
}

pub(crate) fn in_frame(node: &Node, index: u32) -> bool {
    node.node_ref
        .0
        .strip_prefix('f')
        .and_then(|rest| rest.split(':').next())
        .and_then(|number| number.parse::<u32>().ok())
        == Some(index)
}

pub(crate) fn frame_line(frame: &Frame) -> String {
    let origin = if frame.cross_origin {
        " cross-origin"
    } else {
        ""
    };
    format!("frame f{} {}{origin}\n", frame.index, frame.url)
}

fn node_line(node: &Node) -> String {
    let mut line = format!("{} {}", node.node_ref.0, node.role);
    if let Some(name) = node.name.as_deref().filter(|name| !name.is_empty()) {
        line.push(' ');
        line.push_str(&quoted(name));
    }
    for word in state_words(node) {
        line.push(' ');
        line.push_str(&word);
    }
    line.push('\n');
    line
}

/// `"text"` with quotes and backslashes escaped, line breaks as spaces, cut at [`MAX_TEXT`] characters.
pub fn quoted(text: &str) -> String {
    let flat: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut cut: String = flat.chars().take(MAX_TEXT).collect();
    if flat.chars().count() > MAX_TEXT {
        cut.push('…');
    }
    format!("\"{}\"", cut.replace('\\', "\\\\").replace('"', "\\\""))
}
