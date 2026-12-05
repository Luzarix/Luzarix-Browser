//! Typos: a letter replaced by a neighbour on the QWERTY rows (the commonest slip of a finger), noticed after up to
//! two more keys and corrected with Backspace.

use crate::noise::Noise;

const ROWS: [&str; 3] = ["qwertyuiop", "asdfghjkl", "zxcvbnm"];

/// The keys beside `letter` on its row and the rows above and below (lower-case Latin letters only).
pub fn neighbours(letter: char) -> Vec<char> {
    let lower = letter.to_ascii_lowercase();
    let Some((row, column)) = ROWS
        .iter()
        .enumerate()
        .find_map(|(row, keys)| keys.find(lower).map(|column| (row, column)))
    else {
        return Vec::new();
    };
    let mut near = Vec::new();
    for row_keys in &ROWS[row.saturating_sub(1)..=(row + 1).min(ROWS.len() - 1)] {
        let keys: Vec<char> = row_keys.chars().collect();
        for at in column.saturating_sub(1)..=column + 1 {
            if let Some(&key) = keys.get(at)
                && key != lower
            {
                near.push(key);
            }
        }
    }
    near
}

/// A wrong letter for `letter` (same case), when the slip happens.
pub fn slip(letter: char, chance: f64, noise: &mut Noise) -> Option<char> {
    let near = neighbours(letter);
    if near.is_empty() || !noise.chance(chance) {
        return None;
    }
    let index = ((noise.unit() * near.len() as f64) as usize).min(near.len() - 1);
    let wrong = near[index];
    Some(if letter.is_uppercase() {
        wrong.to_ascii_uppercase()
    } else {
        wrong
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neighbours_are_the_keys_around() {
        let mut near = neighbours('s');
        near.sort_unstable();
        assert_eq!(near, ['a', 'c', 'd', 'e', 'q', 'w', 'x', 'z']);
        assert!(neighbours('ж').is_empty());
        assert!(neighbours('P').contains(&'o'));
    }
}
