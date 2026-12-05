//! Typing rhythm: how long a key is held and how long after the previous press the next one comes. Both are
//! log-normal around the preset's medians; a word start, a digit, a capital (Shift first) and above all a key after
//! punctuation take longer, a repeated key a little less.

use crate::noise::Noise;
use crate::preset::Preset;

/// Hold and flight of one key, ms.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Timing {
    /// From the previous press to this one.
    pub flight_ms: f64,
    /// From press to release.
    pub hold_ms: f64,
}

/// How much slower than the median the press of `current` after `previous` is.
pub fn slowdown(previous: Option<char>, current: char) -> f64 {
    let mut factor = 1.0;
    match previous {
        None => factor *= 1.3,
        Some(p) if p == current => factor *= 0.9,
        Some('.' | ',' | '!' | '?' | ';' | ':') => factor *= 1.8,
        Some(p) if p.is_whitespace() => factor *= 1.25,
        Some(_) => {}
    }
    if current.is_ascii_digit() {
        factor *= 1.15;
    }
    if current.is_uppercase() {
        factor *= 1.2;
    }
    factor
}

/// The timing of `current` typed after `previous`.
pub fn timing(previous: Option<char>, current: char, preset: &Preset, noise: &mut Noise) -> Timing {
    let flight = preset.key_interval_ms * slowdown(previous, current);
    Timing {
        flight_ms: noise.lognormal(flight, preset.key_spread),
        hold_ms: noise.lognormal(preset.key_hold_ms, 0.25),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn punctuation_and_word_starts_slow_down() {
        assert!(slowdown(Some('.'), 'a') > slowdown(Some(' '), 'a'));
        assert!(slowdown(Some(' '), 'a') > slowdown(Some('b'), 'a'));
        assert!(slowdown(Some('a'), 'a') < 1.0);
        assert!(slowdown(Some('a'), 'B') > 1.0);
    }
}
