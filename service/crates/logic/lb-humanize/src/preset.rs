//! Parameters of natural input, from published measurements of people at a desktop computer:
//!
//! - pointing: Fitts' law with an intercept of ~0.1–0.2 s and 150–250 ms per bit (MacKenzie 1992; Soukoreff and
//!   MacKenzie 2004: mouse throughput 3.7–4.9 bit/s); speed bell-shaped, peaking a little before half time;
//! - clicks: button held 60–140 ms; a double click's second press 100–200 ms after the first release;
//! - typing (Dhakal et al. 2018, 136 M keystrokes): keys held ~100 ms, 120–350 ms between presses for most people,
//!   longer before a word and after punctuation;
//! - wheel: notches of 100 px (Chrome on Windows), 30–80 ms apart within a flick.
//!
//! `direct` input has no added movement or delays; `natural` uses the values below.

use lb_profile_schema::behavior::InputMode;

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
