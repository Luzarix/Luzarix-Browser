//! Fitts' law: the time of an aimed move grows with the logarithm of distance over target width
//! (Shannon form, `MT = a + b · log2(D / W + 1)`), with the scatter of a person repeating the same move.

use crate::noise::Noise;
use crate::preset::Preset;

/// Index of difficulty in bits.
pub fn difficulty(distance: f64, width: f64) -> f64 {
    (distance / width.max(1.0) + 1.0).log2()
}

/// The duration of a move, ms: Fitts' law with ±12 % log-normal scatter, at least 80 ms.
pub fn duration_ms(distance: f64, width: f64, preset: &Preset, noise: &mut Noise) -> f64 {
    let mean = preset.fitts_a_ms + preset.fitts_b_ms * difficulty(distance, width);
    noise.lognormal(mean, 0.12).max(80.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn difficulty_is_the_shannon_form() {
        assert!((difficulty(300.0, 20.0) - 4.0).abs() < 1e-9);
        assert_eq!(difficulty(0.0, 20.0), 0.0);
    }
}
