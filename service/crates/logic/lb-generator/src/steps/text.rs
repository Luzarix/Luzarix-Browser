//! How a Windows device draws text (ADR 0010): font smoothing, subpixel order and, for part of the devices, the
//! ClearType tuner's contrast and gamma. Every combination is a configuration real PCs have; drawing the tuned
//! values for half of the profiles (more than the real share of tuned PCs) is what makes profiles on one computer
//! draw canvas text differently. macOS has no such settings.

use lb_profile_schema::device::os::OsName;
use serde_json::{Value, json};

use crate::random::Draws;

/// The share of profiles whose ClearType was tuned.
const TUNED: f64 = 0.5;

/// The `text_rendering` of a device, `None` for macOS.
pub fn text_rendering(os: OsName, draws: &mut Draws) -> Option<Value> {
    if os != OsName::Windows {
        return None;
    }
    let smoothing =
        ["cleartype", "standard", "off"][draws.weighted(&[94.0, 5.0, 1.0]).unwrap_or(0)];
    let structure = ["rgb", "bgr", "flat"][draws.weighted(&[93.0, 5.0, 2.0]).unwrap_or(0)];
    let mut out = json!({"smoothing": smoothing, "pixel_structure": structure});
    if draws.chance(TUNED) {
        // The tuner's steps: gamma 1.0 to 2.2 and contrast 0 to 1, by tenths.
        let gamma = f64::from(draws.between(10, 22)) / 10.0;
        let contrast = f64::from(draws.between(0, 10)) / 10.0;
        out["tuned"] = json!({"contrast": contrast, "gamma": gamma});
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use lb_profile_schema::Seed;
    use lb_profile_schema::device::text_rendering::TextRendering;

    #[test]
    fn windows_devices_differ_and_stay_in_range() {
        let mut seen = std::collections::BTreeSet::new();
        for n in 0..200u8 {
            let mut draws = Draws::new(&Seed::from_bytes([n; 32]), "text");
            let value =
                text_rendering(OsName::Windows, &mut draws).expect("Windows has text settings");
            let parsed: TextRendering =
                serde_json::from_value(value.clone()).expect("a valid text_rendering");
            if let Some(tuned) = parsed.tuned {
                assert!(
                    (0.0..=1.0).contains(&tuned.contrast) && (1.0..=2.2).contains(&tuned.gamma)
                );
            }
            seen.insert(value.to_string());
        }
        assert!(seen.len() > 50, "{} kinds", seen.len());
        let mut draws = Draws::new(&Seed::from_bytes([1; 32]), "text");
        assert!(text_rendering(OsName::Macos, &mut draws).is_none());
    }
}
