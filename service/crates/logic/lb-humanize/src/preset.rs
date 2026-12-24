//! Parameters of natural input, from published measurements of people at a desktop computer:
//!
//! - pointing: Fitts' law with an intercept of ~0.1–0.2 s and 150–250 ms per bit (MacKenzie 1992; Soukoreff and
//!   MacKenzie 2004: mouse throughput 3.7–4.9 bit/s); speed bell-shaped, peaking a little before half time;
//! - clicks: button held 60–140 ms; a double click's second press 100–200 ms after the first release;
//! - typing (Dhakal et al. 2018, 136 M keystrokes): keys held ~100 ms, 120–350 ms between presses for most people,
//!   longer before a word and after punctuation;
//! - wheel: notches of 100 px (Chrome on Windows), 30–80 ms apart within a flick.
//!
//! `direct` input has no added movement or delays; `natural` uses the values below, as an average person has them.
//! Every profile is a person of its own (`of_profile`): its pace, its press and its typing are drawn from its seed and
//! stay the same in every run, so two profiles are not one hand.

use lb_profile_schema::Seed;
use lb_profile_schema::behavior::InputMode;

use crate::noise::Noise;

/// Parameters of one profile's input.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Preset {
    /// Natural (true) or direct input.
    pub natural: bool,
    /// Fitts' law: intercept, ms.
    pub fitts_a_ms: f64,
    /// Fitts' law: ms per bit of difficulty.
    pub fitts_b_ms: f64,
    /// Interval of pointer events, ms (a 125 Hz mouse).
    pub pointer_interval_ms: f64,
    /// Largest sideways bend of a path, as a share of its length.
    pub bend: f64,
    /// Moves longer than this (CSS px) may overshoot the target.
    pub overshoot_from_px: f64,
    /// Chance of an overshoot on such a move.
    pub overshoot_chance: f64,
    /// Median time a mouse button is held, ms.
    pub click_hold_ms: f64,
    /// Median pause between arriving and pressing, ms.
    pub aim_pause_ms: f64,
    /// Median time a key is held, ms.
    pub key_hold_ms: f64,
    /// Median time from one key press to the next, ms.
    pub key_interval_ms: f64,
    /// Log-spread of key times.
    pub key_spread: f64,
    /// Chance of a typo per letter when typos are on.
    pub typo_chance: f64,
    /// Pixels of one wheel notch.
    pub wheel_notch_px: f64,
}

impl Preset {
    /// The preset of `mode`.
    pub fn for_mode(mode: InputMode) -> Preset {
        match mode {
            InputMode::Natural => Preset::natural(),
            InputMode::Direct => Preset {
                natural: false,
                ..Preset::natural()
            },
        }
    }

    /// The preset of `mode` with the habits of the person the profile of `seed` is.
    pub fn of_profile(mode: InputMode, seed: &Seed) -> Preset {
        let mut noise = Noise::for_habits(seed);
        let mut around = |typical: f64, spread: f64, low: f64, high: f64| {
            noise.lognormal(typical, spread).clamp(low, high)
        };
        let average = Preset::for_mode(mode);
        Preset {
            fitts_a_ms: around(average.fitts_a_ms, 0.15, 100.0, 200.0),
            fitts_b_ms: around(average.fitts_b_ms, 0.12, 155.0, 250.0),
            bend: around(average.bend, 0.25, 0.06, 0.2),
            overshoot_chance: around(average.overshoot_chance, 0.3, 0.15, 0.6),
            click_hold_ms: around(average.click_hold_ms, 0.15, 65.0, 135.0),
            aim_pause_ms: around(average.aim_pause_ms, 0.3, 60.0, 220.0),
            key_hold_ms: around(average.key_hold_ms, 0.13, 75.0, 135.0),
            key_interval_ms: around(average.key_interval_ms, 0.22, 120.0, 290.0),
            key_spread: around(average.key_spread, 0.12, 0.27, 0.45),
            ..average
        }
    }

    /// Natural input of an average adult with a mouse.
    pub fn natural() -> Preset {
        Preset {
            natural: true,
            fitts_a_ms: 140.0,
            fitts_b_ms: 200.0,
            pointer_interval_ms: 8.0,
            bend: 0.12,
            overshoot_from_px: 250.0,
            overshoot_chance: 0.35,
            click_hold_ms: 95.0,
            aim_pause_ms: 110.0,
            key_hold_ms: 100.0,
            key_interval_ms: 175.0,
            key_spread: 0.35,
            typo_chance: 0.02,
            wheel_notch_px: 100.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_profile_is_one_person_of_its_own() {
        let person =
            |byte: u8| Preset::of_profile(InputMode::Natural, &Seed::from_bytes([byte; Seed::LEN]));
        assert_eq!(person(1), person(1));
        let holds: std::collections::BTreeSet<u64> = (0..50)
            .map(|byte| person(byte).click_hold_ms.to_bits())
            .collect();
        assert!(holds.len() > 45, "{} hands of 50", holds.len());
        let direct = Preset::of_profile(InputMode::Direct, &Seed::from_bytes([1; Seed::LEN]));
        assert!(!direct.natural);
    }
}
