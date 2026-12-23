//! Comparing two collections: every signal must be equal, except timing signals within their tolerance.

use std::fmt::Write as _;

use serde_json::Value;

use crate::collect::Signals;

/// Timing signals and how far two runs of the same browser may drift apart.
const TOLERANCES: &[(&str, f64)] = &[("animationFrameRate", 3.0), ("timerDrift", 4.0)];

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
            "# Parity: {first} vs {second}\n\n{verdict}: {} signals compared, {} differences\n",
            self.compared,
            self.differences.len()
        );
        if self.differences.is_empty() {
            return out;
        }
        let _ = write!(
            out,
            "\n## Differences\n\n| Signal | {first} | {second} |\n|---|---|---|\n"
        );
        for row in &self.differences {
            let _ = writeln!(
                out,
                "| `{}` | `{}` | `{}` |",
                row.signal, row.first, row.second
            );
        }
        out
    }
}

/// Compares two collections.
pub fn compare(first: &Signals, second: &Signals) -> Report {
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
        report.differences.push(Difference {
            signal: name.clone(),
            first: a.clone(),
            second: b.clone(),
        });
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
        let report = compare(&a, &a.clone());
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
        let report = compare(&a, &b);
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
    fn timing_drifts_within_tolerance_and_a_canvas_hash_never() {
        let run = |rate: u32, canvas: &str| {
            signals(&[
                ("animationFrameRate", json!(rate)),
                ("canvasHash", json!(canvas)),
            ])
        };
        let a = run(60, "a1");
        assert!(compare(&a, &run(59, "a1")).passed());
        assert!(
            !compare(&a, &run(60, "b2")).passed(),
            "the canvas is drawn alike everywhere"
        );
        assert!(!compare(&a, &run(30, "a1")).passed(), "30 fps is not 60");
    }
}
