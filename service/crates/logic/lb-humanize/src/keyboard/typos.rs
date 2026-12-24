//! Typos: a letter replaced by the one of a key beside it on the profile's layout (the commonest slip of a finger),
//! noticed after up to two more keys and corrected with Backspace.

use super::layout::Keyboard;
use crate::noise::Noise;

const ROWS: [&[&str]; 3] = [
    &[
        "KeyQ",
        "KeyW",
        "KeyE",
        "KeyR",
        "KeyT",
        "KeyY",
        "KeyU",
        "KeyI",
        "KeyO",
        "KeyP",
        "BracketLeft",
        "BracketRight",
    ],
    &[
        "KeyA",
        "KeyS",
        "KeyD",
        "KeyF",
        "KeyG",
        "KeyH",
        "KeyJ",
        "KeyK",
        "KeyL",
        "Semicolon",
        "Quote",
    ],
    &[
        "KeyZ", "KeyX", "KeyC", "KeyV", "KeyB", "KeyN", "KeyM", "Comma", "Period",
    ],
];

/// The keys beside `code` on its row and the rows above and below.
fn keys_around(code: &str) -> Vec<&'static str> {
    let Some((row, column)) = ROWS.iter().enumerate().find_map(|(row, keys)| {
        let column = keys.iter().position(|key| *key == code)?;
        Some((row, column))
    }) else {
        return Vec::new();
    };
    let mut near = Vec::new();
    for row_keys in &ROWS[row.saturating_sub(1)..=(row + 1).min(ROWS.len() - 1)] {
        for at in column.saturating_sub(1)..=column + 1 {
            if let Some(&key) = row_keys.get(at)
                && key != code
            {
                near.push(key);
            }
        }
    }
    near
}

/// The letters around `letter` on `keyboard`, in its case.
pub fn neighbours(letter: char, keyboard: Keyboard) -> Vec<char> {
    if !letter.is_alphabetic() {
        return Vec::new();
    }
    keyboard.letters_of(letter, keys_around)
}

/// A wrong letter for `letter` (same case), when the slip happens.
pub fn slip(letter: char, chance: f64, keyboard: Keyboard, noise: &mut Noise) -> Option<char> {
    let near = neighbours(letter, keyboard);
    if near.is_empty() || !noise.chance(chance) {
        return None;
    }
    let index = ((noise.unit() * near.len() as f64) as usize).min(near.len() - 1);
    Some(near[index])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neighbours_are_the_keys_around() {
        let around = |letter, layout| {
            let mut near = neighbours(letter, Keyboard::of(layout));
            near.sort_unstable();
            near
        };
        assert_eq!(
            around('s', "en-US"),
            ['a', 'c', 'd', 'e', 'q', 'w', 'x', 'z']
        );
        assert_eq!(
            around('s', "fr-FR"),
            ['a', 'c', 'd', 'e', 'q', 'w', 'x', 'z']
        );
        assert!(around('a', "fr-FR").contains(&'z'));
        assert!(around('P', "en-US").contains(&'O'));
        assert!(around('ж', "ru-RU").contains(&'э'));
        assert!(around('ж', "en-US").is_empty() && around('1', "en-US").is_empty());
    }
}
