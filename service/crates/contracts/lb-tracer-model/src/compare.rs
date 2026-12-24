//! The changes between two models of one page: pure, so a client can check itself against it.

use std::collections::{BTreeSet, HashMap};

use crate::diff::ModelDiff;
use crate::frame::Frame;
use crate::node::{Node, NodeRef};
use crate::page::PageModel;

/// More changed nodes than this, and more than half of the page, are no longer worth telling one by one.
const MANY: usize = 200;

/// The changes that lead from `old` to `new`, two models of the same document made with the same options.
pub fn between(old: &PageModel, new: &PageModel) -> ModelDiff {
    let mut diff = ModelDiff {
        url: (old.url != new.url).then(|| new.url.clone()),
        title: (old.title != new.title).then(|| new.title.clone()),
        ..reset(old.revision, new.revision)
    };
    diff.reset = false;
    diff.frames_removed = without_equal(&old.frames, &new.frames)
        .map(|frame| frame.index)
        .collect();
    diff.frames_added = without_equal(&new.frames, &old.frames).cloned().collect();
    let gone: BTreeSet<u32> = diff.frames_removed.iter().copied().collect();
    let mut before: HashMap<&NodeRef, &Node> = old
        .nodes
        .iter()
        .filter(|node| frame_of(node).is_none_or(|frame| !gone.contains(&frame)))
        .map(|node| (&node.node_ref, node))
        .collect();
    for node in &new.nodes {
        match before.remove(&node.node_ref) {
            None => diff.added.push(node.clone()),
            Some(was) if was != node => diff.changed.push(node.clone()),
            Some(_) => {}
        }
    }
    let missing = old
        .nodes
        .iter()
        .filter(|node| before.contains_key(&node.node_ref));
    diff.removed = missing.map(|node| node.node_ref.clone()).collect();
    let changes = diff.added.len() + diff.changed.len() + diff.removed.len();
    if changes > MANY && changes * 2 > new.nodes.len() {
        return reset(old.revision, new.revision);
    }
    diff
}

/// "Take a new snapshot": the changes from `from` to `to` are not told.
pub fn reset(from: u64, to: u64) -> ModelDiff {
    ModelDiff {
        from,
        to,
        reset: true,
        url: None,
        title: None,
        frames_added: Vec::new(),
        frames_removed: Vec::new(),
        added: Vec::new(),
        changed: Vec::new(),
        removed: Vec::new(),
    }
}

/// The inner frames of `frames` that `others` has not, or has with another document (the main frame stays the main
/// frame: its address is the page's).
fn without_equal<'a>(frames: &'a [Frame], others: &'a [Frame]) -> impl Iterator<Item = &'a Frame> {
    frames
        .iter()
        .filter(|frame| frame.index != 0 && !others.contains(frame))
}

/// The frame of a node reference `f<frame>:n<node>`.
fn frame_of(node: &Node) -> Option<u32> {
    let (frame, _) = node.node_ref.0.strip_prefix('f')?.split_once(':')?;
    frame.parse().ok()
}
