//! What a recorded page shows after input: the wheel scrolls it, a click gives a `<select>` the keyboard, keys move
//! and choose in it like in Chrome (a menu takes the choice with Enter, an open list at once).

use std::collections::BTreeMap;

use lb_api::common::input::{InputEvent, KeyAction, Modifier, MouseAction};
use lb_control::element::ListOption;
use lb_tracer_model::PageModel;
use lb_tracer_model::node::Node;

use crate::model_lookup;

/// The state of the active page since it was loaded.
#[derive(Debug, Default)]
pub struct PageView {
    /// Scrolled down, CSS px.
    pub scrolled: f64,
    /// Chosen options of the lists that were changed, by node reference.
    chosen: BTreeMap<String, Vec<usize>>,
    list: Option<OpenList>,
}

/// The list that has the keyboard.
#[derive(Debug)]
struct OpenList {
    node: String,
    menu: bool,
    at: usize,
}

impl PageView {
    /// The options of `node` in `model` as they are now.
    pub fn options(&self, model: &PageModel, node: &Node) -> Vec<ListOption> {
        let items = model
            .nodes
            .iter()
            .filter(|n| n.role == "option" && n.parent.as_ref() == Some(&node.node_ref));
        let changed = self.chosen.get(&node.node_ref.0);
        items
            .enumerate()
            .map(|(index, option)| ListOption {
                value: option.state.value.clone().unwrap_or_default(),
                label: option.name.clone().unwrap_or_default(),
                selected: changed.map_or(option.state.selected, |c| c.contains(&index)),
                disabled: option.state.disabled,
            })
            .collect()
    }

    /// Takes one input event of the page `model` describes.
    pub fn take(&mut self, model: &PageModel, event: &InputEvent) {
        match event {
            InputEvent::Wheel(wheel) => {
                let end = (model.scroll.height - model.viewport.height).max(0.0);
                self.scrolled = (self.scrolled + wheel.delta_y).clamp(0.0, end);
            }
            InputEvent::Mouse(mouse) if mouse.action == MouseAction::Up => {
                let under = model_lookup::at_point(model, mouse.x, mouse.y + self.scrolled);
                self.list = under
                    .filter(|node| node.tag.as_deref() == Some("select"))
                    .map(|node| self.opened(model, node));
            }
            InputEvent::Key(key) if key.action == KeyAction::Down => {
                let name = key.key.as_deref().unwrap_or_default();
                self.key(model, name, key.modifiers.contains(&Modifier::Control));
            }
            _ => {}
        }
    }

    fn opened(&self, model: &PageModel, node: &Node) -> OpenList {
        let options = self.options(model, node);
        OpenList {
            node: node.node_ref.0.clone(),
            menu: node.role == "combobox",
            at: options.iter().position(|o| o.selected).unwrap_or(0),
        }
    }

    fn key(&mut self, model: &PageModel, name: &str, held: bool) {
        let Some(mut list) = self.list.take() else {
            return;
        };
        let Some(node) = model.nodes.iter().find(|n| n.node_ref.0 == list.node) else {
            return;
        };
        let options = self.options(model, node);
        let enabled = |index: &usize| !options[*index].disabled;
        let moved = match name {
            "ArrowDown" => (list.at + 1..options.len()).find(enabled),
            "ArrowUp" => (0..list.at).rev().find(enabled),
            "Home" => (0..options.len()).find(enabled),
            "End" => (0..options.len()).rev().find(enabled),
            _ => None,
        };
        list.at = moved.unwrap_or(list.at);
        if name == "Enter" && list.menu {
            self.chosen.insert(list.node, vec![list.at]);
            return;
        }
        if !list.menu && moved.is_some() && !held {
            self.chosen.insert(list.node.clone(), vec![list.at]);
        }
        if !list.menu && name == " " && held {
            let chosen = self.chosen.entry(list.node.clone()).or_default();
            if let Some(place) = chosen.iter().position(|index| *index == list.at) {
                chosen.remove(place);
            } else {
                chosen.push(list.at);
            }
        }
        self.list = Some(list);
    }
}
