//! How a Windows device draws text (ADR 0010): font smoothing, subpixel order and, where the user ran the ClearType
//! Text Tuner, DirectWrite's enhanced contrast and gamma. Every value is one the tuner really leaves: it writes
//! `FontSmoothingGamma` 1000 to 2200 in steps of 200 and `EnhancedContrastLevel` 0, 50, 100, 200, 300 or 400
//! (contrast 0 to 4, which Chrome clamps to 0 to 1), and it starts from the current settings, so the defaults (1400,
//! 50) are its most common outcome. A PC that never ran it has no tuner key: Chrome draws with Skia's own contrast and
//! gamma and the system's subpixel order, RGB unless changed. The tuned share is an estimate (no public data); real
//! outcomes, not a uniform spread, keep a profile's text from being rare (2026-12-19: tuned values outside the tuner's
//! steps were labelled "Octo" by anti.bot). Smoothing switched to greyscale or off is not drawn, though a profile may
//! have it: Windows sets it for remote desktops and in virtual machines, which is what a site would take the computer
//! for, and the text on the user's own screen is ragged. The same goes for a "flat" pixel structure. macOS has no such
//! settings.

use lb_profile_schema::device::os::OsName;
use serde_json::{Value, json};

use crate::random::Draws;

/// The share of PCs whose ClearType was tuned (an estimate: about one in seven).
const TUNED: f64 = 0.15;
/// `EnhancedContrastLevel` choices of the tuner and how often each is the outcome.
const CONTRAST_LEVELS: [(u32, f64); 6] = [
    (0, 6.0),
    (50, 58.0),
    (100, 16.0),
    (200, 10.0),
    (300, 6.0),
    (400, 4.0),
];
/// `FontSmoothingGamma` choices of the tuner and how often each is the outcome.
const GAMMA_LEVELS: [(u32, f64); 7] = [
    (1000, 4.0),
    (1200, 14.0),
    (1400, 40.0),
    (1600, 20.0),
    (1800, 12.0),
    (2000, 6.0),
    (2200, 4.0),
];

/// The `text_rendering` of a device, `None` for macOS.
pub fn text_rendering(os: OsName, draws: &mut Draws) -> Option<Value> {
    if os != OsName::Windows {
        return None;
    }
    if !draws.chance(TUNED) {
        // Never tuned: ClearType as Windows ships it.
        return Some(json!({"smoothing": "cleartype", "pixel_structure": "rgb"}));
    }
    let structure = if draws.chance(0.04) { "bgr" } else { "rgb" };
    let contrast = level(draws, &CONTRAST_LEVELS).min(100);
    let gamma = level(draws, &GAMMA_LEVELS);
    Some(json!({
        "smoothing": "cleartype",
        "pixel_structure": structure,
        "tuned": {"contrast": f64::from(contrast) / 100.0, "gamma": f64::from(gamma) / 1000.0},
    }))
}

fn level(draws: &mut Draws, choices: &[(u32, f64)]) -> u32 {
    let weights: Vec<f64> = choices.iter().map(|(_, weight)| *weight).collect();
    choices[draws.weighted(&weights).unwrap_or(0)].0
}

#[cfg(test)]
mod tests {
    use super::*;
    use lb_profile_schema::Seed;
    use lb_profile_schema::device::text_rendering::{PixelStructure, Smoothing, TextRendering};

    fn draw(n: u16) -> TextRendering {
        let mut seed = [0u8; 32];
        seed[..2].copy_from_slice(&n.to_le_bytes());
        let mut draws = Draws::new(&Seed::from_bytes(seed), "text");
        let value = text_rendering(OsName::Windows, &mut draws).expect("Windows has text settings");
        serde_json::from_value(value).expect("a valid text_rendering")
    }

    #[test]
    fn every_value_is_a_tuner_outcome() {
        let gammas = [1.0, 1.2, 1.4, 1.6, 1.8, 2.0, 2.2];
        for n in 0..2000 {
            let text = draw(n);
            assert_eq!(text.smoothing, Smoothing::Cleartype, "{text:?}");
            assert_ne!(text.pixel_structure, PixelStructure::Flat, "{text:?}");
            match text.tuned {
                Some(tuned) => {
                    assert!([0.0, 0.5, 1.0].contains(&tuned.contrast), "{tuned:?}");
                    assert!(
                        gammas.iter().any(|g| (g - tuned.gamma).abs() < 1e-9),
                        "{tuned:?}"
                    );
                }
                None => assert_eq!(text.pixel_structure, PixelStructure::Rgb),
            }
        }
    }

    #[test]
    fn about_one_in_seven_is_tuned_and_defaults_lead() {
        let all: Vec<TextRendering> = (0..4000).map(draw).collect();
        let tuned: Vec<_> = all.iter().filter_map(|t| t.tuned).collect();
        let share = tuned.len() as f64 / all.len() as f64;
        assert!((0.12..0.18).contains(&share), "tuned share {share}");
        let defaults = tuned
            .iter()
            .filter(|t| t.contrast == 0.5 && (t.gamma - 1.4).abs() < 1e-9)
            .count();
        assert!(
            defaults * 6 > tuned.len(),
            "{defaults} of {} at the defaults",
            tuned.len()
        );
        let mut draws = Draws::new(&Seed::from_bytes([1; 32]), "text");
        assert!(text_rendering(OsName::Macos, &mut draws).is_none());
    }
}
