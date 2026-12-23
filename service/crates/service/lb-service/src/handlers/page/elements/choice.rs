//! Which keys choose options of a list: the arrows, Home and End for near ones, the first letters of a far one, the
//! way Blink's lists take them. Pure; positions are indices into the list's options.

use std::iter::repeat_n;

use lb_api::ErrorKind;
use lb_control::element::ListOption;

use crate::errors::{ApiResult, error};

/// Longest way with the arrows when letters could do.
const FEW_ARROWS: usize = 15;

/// One step of a choice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Step {
    /// A key.
    Key(&'static str),
    /// A key with the shortcut modifier held: in a list of many choices it moves without choosing, or toggles.
    Held(&'static str),
    /// Letters the list jumps by.
    Letters(String),
}

/// Positions of the options `values` name, by value or else by label, in the list's order.
pub(super) fn wanted(options: &[ListOption], values: &[String]) -> ApiResult<Vec<usize>> {
    let mut found = Vec::new();
    for value in values {
        let by_value = options.iter().position(|option| option.value == *value);
        let by_label = || options.iter().position(|o| o.label.trim() == value.trim());
        let Some(index) = by_value.or_else(by_label) else {
            return Err(error(ErrorKind::NotFound, "no such option in the list")
                .with_detail(value.as_str()));
        };
        if options[index].disabled {
            return Err(
                error(ErrorKind::NotActionable, "the option is disabled").with_detail(&*value)
            );
        }
        found.push(index);
    }
    found.sort_unstable();
    found.dedup();
    Ok(found)
}

/// Positions of the chosen options.
pub(super) fn chosen(options: &[ListOption]) -> Vec<usize> {
    (0..options.len())
        .filter(|index| options[*index].selected)
        .collect()
}

/// The way to `to` in an open menu, and Enter; by letters only when `letters` may be typed.
pub(super) fn menu_steps(options: &[ListOption], to: usize, letters: bool) -> Vec<Step> {
    let from = chosen(options).first().copied();
    let place = |index: usize| options[..index].iter().filter(|o| !o.disabled).count();
    let (target, last) = (place(to), place(options.len()).saturating_sub(1));
    let from_here = from.map(|from| (place(from), Vec::new()));
    let ways = [
        from_here,
        Some((0, vec![Step::Key("Home")])),
        Some((last, vec![Step::Key("End")])),
    ];
    let way = |(start, mut steps): (usize, Vec<Step>)| {
        let key = if target < start {
            "ArrowUp"
        } else {
            "ArrowDown"
        };
        steps.extend(repeat_n(Step::Key(key), target.abs_diff(start)));
        steps
    };
    let mut steps = ways.into_iter().flatten().map(way).min_by_key(Vec::len);
    if letters && steps.as_ref().is_none_or(|steps| steps.len() > FEW_ARROWS) {
        steps = letters_to(options, from, to)
            .map(|text| vec![Step::Letters(text)])
            .or(steps);
    }
    let mut steps = steps.unwrap_or_default();
    steps.push(Step::Key("Enter"));
    steps
}

/// The way over an open list (not a menu) that chooses exactly `to`, positions in order.
pub(super) fn list_steps(options: &[ListOption], to: &[usize]) -> Vec<Step> {
    let gap = |from: usize, to: usize| options[from..to].iter().filter(|o| !o.disabled).count();
    let mut steps = vec![Step::Key("Home")];
    let mut at = 0;
    for (index, position) in to.iter().enumerate() {
        let step = if index == 0 {
            Step::Key("ArrowDown")
        } else {
            Step::Held("ArrowDown")
        };
        steps.extend(repeat_n(step, gap(at, *position)));
        if index > 0 {
            steps.push(Step::Held(" "));
        }
        at = *position;
    }
    steps
}

/// The first letters of the option `to` that make the list jump to it from `from`.
fn letters_to(options: &[ListOption], from: Option<usize>, to: usize) -> Option<String> {
    let label: Vec<char> = options[to].label.trim().chars().collect();
    let mut at = from.unwrap_or(0);
    for length in 1..=label.len() {
        let typed: String = label[..length].iter().collect();
        // One letter goes to the next option with it, more letters may stay on the current one.
        let start = at + usize::from(length == 1);
        at = (0..options.len())
            .map(|step| (start + step) % options.len())
            .find(|index| begins_with(&options[*index], &typed))?;
        let same_letter = label[..length].iter().all(|c| *c == label[0]);
        if at == to && (length == 1 || !same_letter) {
            return Some(typed);
        }
    }
    None
}

fn begins_with(option: &ListOption, typed: &str) -> bool {
    let label = option.label.trim().to_lowercase();
    !option.disabled && label.starts_with(&typed.to_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(labels: &[&str], selected: &[usize]) -> Vec<ListOption> {
        labels
            .iter()
            .enumerate()
            .map(|(index, label)| ListOption {
                value: format!("v{index}"),
                label: label.trim_start_matches('-').to_string(),
                selected: selected.contains(&index),
                disabled: label.starts_with('-'),
            })
            .collect()
    }

    fn keys(steps: &[Step]) -> String {
        let name = |step: &Step| match step {
            Step::Key(key) => key.to_string(),
            Step::Held(key) => format!("+{key}"),
            Step::Letters(text) => format!("'{text}'"),
        };
        steps.iter().map(name).collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn options_are_named_by_value_or_label() {
        let options = list(&["Red", "-Green", "Blue"], &[0]);
        let names = |names: &[&str]| names.iter().map(|n| n.to_string()).collect::<Vec<_>>();
        let found = wanted(&options, &names(&["Blue", "v0"])).expect("found");
        assert_eq!(found, [0, 2]);
        let missing = wanted(&options, &names(&["Pink"])).expect_err("no such option");
        assert_eq!(missing.data.kind, ErrorKind::NotFound);
        let disabled = wanted(&options, &names(&["Green"])).expect_err("disabled");
        assert_eq!(disabled.data.kind, ErrorKind::NotActionable);
    }

    #[test]
    fn a_menu_takes_the_shortest_way() {
        let options = list(&["Choose", "-Red", "Green", "Blue", "White", "Black"], &[0]);
        let way = |to| keys(&menu_steps(&options, to, true));
        assert_eq!(way(2), "ArrowDown Enter", "disabled options are skipped");
        assert_eq!(way(3), "ArrowDown ArrowDown Enter");
        assert_eq!(way(5), "End Enter");
        assert_eq!(way(4), "End ArrowUp Enter");
    }

    #[test]
    fn far_options_are_found_by_letters() {
        let mut labels = vec!["Austria"; 20];
        labels.extend(["Georgia", "Germany", "Ghana"]);
        labels.extend(vec!["Zambia"; 20]);
        let options = list(&labels, &[0]);
        assert_eq!(keys(&menu_steps(&options, 21, true)), "'Ger' Enter");
        assert_eq!(keys(&menu_steps(&options, 20, true)), "'G' Enter");
        let arrows = menu_steps(&options, 21, false);
        assert_eq!(
            arrows.len(),
            22,
            "without letters the arrows go all the way"
        );
    }

    #[test]
    fn a_list_of_many_choices_is_toggled() {
        let options = list(&["A", "-B", "C", "D", "E"], &[4]);
        assert_eq!(keys(&list_steps(&options, &[2])), "Home ArrowDown");
        assert_eq!(
            keys(&list_steps(&options, &[0, 2, 4])),
            "Home +ArrowDown +  +ArrowDown +ArrowDown + "
        );
    }
}
