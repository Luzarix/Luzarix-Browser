//! Comparing two collections: every signal must be equal, except timing signals within their tolerance and — when
//! comparing with real Chrome — the deterministic noise, which is reported as intended instead of as a difference.

use std::fmt::Write as _;

use serde_json::Value;

use crate::collect::Signals;

/// Timing signals and how far two runs of the same browser may drift apart.
const TOLERANCES: &[(&str, f64)] = &[("animationFrameRate", 3.0), ("timerDrift", 4.0)];
/// Signals that carry the profile's noise (equal in two modes of one profile, different from real Chrome).
const NOISE: &[&str] = &["canvasHash", "audioHash"];

/// How to compare.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Options {
    /// The noise signals may differ (a profile against real Chrome of the same version).
    pub noise_allowed: bool,
}

/// One signal that is not the same.
#[derive(Debug, Clone, PartialEq)]
pub struct Difference {
    /// Dotted name.
    pub signal: String,
    /// In the first collection (`null` when missing).
    pub first: Value,
    /// In the second collection (`null` when missing).
    pub second: Value,
}

/// The outcome of a comparison.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Report {
    /// Signals compared.
    pub compared: usize,
    /// Differences that fail the comparison.
    pub differences: Vec<Difference>,
    /// Differences that are intended (noise, with `noise_allowed`).
    pub intended: Vec<Difference>,
}

impl Report {
    /// No difference fails it.
    pub fn passed(&self) -> bool {
        self.differences.is_empty()
    }

    /// The report as Markdown.
    pub fn to_markdown(&self, first: &str, second: &str) -> String {
        let verdict = if self.passed() { "passed" } else { "FAILED" };
        let mut out = format!(
            "# Parity: {first} vs {second}\n\n{verdict}: {} signals compared, {} differences, {} intended\n",
            self.compared,
            self.differences.len(),
            self.intended.len()
        );
        for (title, rows) in [
            ("Differences", &self.differences),
            ("Intended (noise)", &self.intended),
        ] {
            if rows.is_empty() {
                continue;
            }
            let _ = write!(
                out,
                "\n## {title}\n\n| Signal | {first} | {second} |\n|---|---|---|\n"
            );
            for row in rows {
                let _ = writeln!(
                    out,
                    "| `{}` | `{}` | `{}` |",
                    row.signal, row.first, row.second
                );
            }
        }
        out
    }
}

/// Compares two collections.
pub fn compare(first: &Signals, second: &Signals, options: Options) -> Report {
    let mut report = Report::default();
    let names: std::collections::BTreeSet<&String> = first.keys().chain(second.keys()).collect();
    for name in names {
        report.compared += 1;
        let (a, b) = (
            first.get(name).unwrap_or(&Value::Null),
            second.get(name).unwrap_or(&Value::Null),
        );
        if a == b || within_tolerance(name, a, b) {
            continue;
        }
        let difference = Difference {
            signal: name.clone(),
            first: a.clone(),
            second: b.clone(),
        };
        if options.noise_allowed && NOISE.contains(&name.as_str()) {
            report.intended.push(difference);
        } else {
            report.differences.push(difference);
        }
    }
    report
}

fn within_tolerance(name: &str, a: &Value, b: &Value) -> bool {
    let Some(&(_, tolerance)) = TOLERANCES.iter().find(|(signal, _)| *signal == name) else {
        return false;
    };
    match (a.as_f64(), b.as_f64()) {
        (Some(a), Some(b)) => (a - b).abs() <= tolerance,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn signals(pairs: &[(&str, Value)]) -> Signals {
        pairs
            .iter()
            .map(|(name, value)| ((*name).to_string(), value.clone()))
            .collect()
    }

    #[test]
    fn equal_collections_pass() {
        let a = signals(&[("screen.width", json!(1920)), ("fonts", json!(["Arial"]))]);
        let report = compare(&a, &a.clone(), Options::default());
        assert!(report.passed());
        assert_eq!(report.compared, 2);
    }

    #[test]
    fn a_changed_or_missing_signal_fails() {
        let a = signals(&[
            ("focus.hasFocus", json!(true)),
            ("screen.width", json!(1920)),
        ]);
        let b = signals(&[("focus.hasFocus", json!(false))]);
        let report = compare(&a, &b, Options::default());
        let names: Vec<&str> = report
            .differences
            .iter()
            .map(|d| d.signal.as_str())
            .collect();
        assert_eq!(names, ["focus.hasFocus", "screen.width"]);
        assert!(
            report
                .to_markdown("visible", "offscreen")
                .contains("FAILED")
        );
    }

    #[test]
    fn timing_drifts_within_tolerance_and_noise_only_where_allowed() {
        let a = signals(&[
            ("animationFrameRate", json!(60)),
            ("canvasHash", json!("a1")),
        ]);
        let b = signals(&[
            ("animationFrameRate", json!(59)),
            ("canvasHash", json!("b2")),
        ]);
        assert!(
            !compare(&a, &b, Options::default()).passed(),
            "two modes of one profile share the noise"
        );
        let against_chrome = compare(
            &a,
            &b,
            Options {
                noise_allowed: true,
            },
        );
        assert!(against_chrome.passed());
        assert_eq!(against_chrome.intended.len(), 1);
        let far = signals(&[
            ("animationFrameRate", json!(30)),
            ("canvasHash", json!("a1")),
        ]);
        assert!(
            !compare(&a, &far, Options::default()).passed(),
            "30 fps is not 60"
        );
    }
}
