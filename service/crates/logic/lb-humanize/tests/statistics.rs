//! Natural input against published human ranges (see `preset.rs`): pointing throughput 3.5–6 bit/s, paths a few
//! per cent longer than straight, bell-shaped speed peaking before half time, clicks held 60–140 ms, typing at
//! 120–350 ms per key with ~100 ms holds and a human spread, wheel notches and trackpad deltas that add up.

use lb_humanize::keyboard::layout::Keyboard;
use lb_humanize::keyboard::plan_text;
use lb_humanize::noise::Noise;
use lb_humanize::pointer::{Sample, fitts, plan_move};
use lb_humanize::scroll::{ScrollDevice, plan_scroll};
use lb_humanize::{Point, Preset};
use lb_profile_schema::Seed;

fn noise(byte: u8) -> Noise {
    Noise::from_seed(&Seed::from_bytes([byte; Seed::LEN]))
}

fn mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len() as f64
}

/// Moves of 60–1200 px to targets 12–80 px wide, in every direction.
fn moves(count: usize, noise: &mut Noise) -> Vec<(Point, Point, f64, Vec<Sample>)> {
    let preset = Preset::natural();
    (0..count)
        .map(|_| {
            let from = Point::at(noise.between(0.0, 1920.0), noise.between(0.0, 1080.0));
            let (angle, distance) = (
                noise.between(0.0, std::f64::consts::TAU),
                noise.between(60.0, 1200.0),
            );
            let to = from.offset(distance * angle.cos(), distance * angle.sin());
            let width = noise.between(12.0, 80.0);
            let samples = plan_move(from, to, width, &preset, noise);
            (from, to, width, samples)
        })
        .collect()
}

#[test]
fn pointing_throughput_is_human() {
    let mut noise = noise(11);
    let throughputs: Vec<f64> = moves(400, &mut noise)
        .iter()
        .map(|(from, to, width, samples)| {
            let time = samples.last().map_or(1.0, |s| s.at_ms) / 1000.0;
            fitts::difficulty(from.distance(*to), *width) / time
        })
        .collect();
    let throughput = mean(&throughputs);
    println!("pointing throughput {throughput:.2} bit/s");
    assert!((3.5..6.0).contains(&throughput), "{throughput:.2} bit/s");
}

#[test]
fn paths_bow_slightly_and_speed_is_bell_shaped() {
    let mut noise = noise(12);
    let preset = Preset::natural();
    let (mut ratios, mut peaks, mut peak_times) = (Vec::new(), Vec::new(), Vec::new());
    for _ in 0..300 {
        let (from, to) = (
            Point::at(100.0, 500.0),
            Point::at(100.0 + noise.between(200.0, 900.0), 520.0),
        );
        let samples = plan_move(
            from,
            to,
            30.0,
            &Preset {
                overshoot_chance: 0.0,
                ..preset
            },
            &mut noise,
        );
        let mut path = vec![(0.0, from)];
        path.extend(samples.iter().map(|s| (s.at_ms, s.point)));
        let length: f64 = path.windows(2).map(|w| w[0].1.distance(w[1].1)).sum();
        ratios.push(length / from.distance(to));
        // Speed over windows of three samples smooths the hand's tremor.
        let speeds: Vec<(f64, f64)> = path
            .windows(4)
            .map(|w| (w[1].0, w[0].1.distance(w[3].1) / (w[3].0 - w[0].0)))
            .collect();
        let duration = path.last().map_or(1.0, |p| p.0);
        let average = from.distance(to) / duration;
        let (peak_at, peak) =
            speeds.iter().fold(
                (0.0, 0.0f64),
                |best, s| if s.1 > best.1 { *s } else { best },
            );
        peaks.push(peak / average);
        peak_times.push(peak_at / duration);
    }
    let ratio = mean(&ratios);
    let (peak, peak_time) = (mean(&peaks), mean(&peak_times));
    println!(
        "path / straight {ratio:.4}, peak / mean speed {peak:.2} at {peak_time:.2} of the move"
    );
    assert!((1.003..1.10).contains(&ratio), "path / straight {ratio:.4}");
    assert!((1.4..2.4).contains(&peak), "peak / mean speed {peak:.2}");
    assert!(
        (0.3..0.55).contains(&peak_time),
        "peak at {peak_time:.2} of the move"
    );
}

/// Steps between whole pixels that go back at once, as a share of all.
fn to_and_fro(samples: &[Sample]) -> f64 {
    let mut pixels: Vec<(i64, i64)> = samples
        .iter()
        .map(|s| (s.point.x.round() as i64, s.point.y.round() as i64))
        .collect();
    pixels.dedup();
    let back = pixels
        .windows(3)
        .filter(|w| {
            (w[1].0 - w[0].0) * (w[2].0 - w[1].0) < 0 || (w[1].1 - w[0].1) * (w[2].1 - w[1].1) < 0
        })
        .count();
    back as f64 / pixels.len() as f64
}

#[test]
fn a_hand_does_not_jump_to_and_fro() {
    let mut noise = noise(15);
    let shares: Vec<f64> = moves(400, &mut noise)
        .iter()
        .map(|(.., samples)| to_and_fro(samples))
        .collect();
    let share = mean(&shares);
    println!("steps back at once {:.1} %", share * 100.0);
    assert!(share < 0.03, "{:.1} %", share * 100.0);
}

#[test]
fn typing_has_the_rhythm_of_a_typist() {
    let mut noise = noise(13);
    let text = "the quick brown fox jumps over the lazy dog, then it rests. ".repeat(20);
    let strokes = plan_text(
        &text,
        false,
        Keyboard::of("en-US"),
        &Preset::natural(),
        &mut noise,
    );
    let flights: Vec<f64> = strokes.iter().skip(1).map(|s| s.timing.flight_ms).collect();
    let holds: Vec<f64> = strokes.iter().map(|s| s.timing.hold_ms).collect();
    let interval = mean(&flights);
    assert!(
        (120.0..350.0).contains(&interval),
        "{interval:.0} ms between keys"
    );
    let hold = mean(&holds);
    assert!((70.0..160.0).contains(&hold), "{hold:.0} ms held");
    let spread =
        (flights.iter().map(|f| (f - interval).powi(2)).sum::<f64>() / flights.len() as f64).sqrt();
    let variation = spread / interval;
    println!("typing: {interval:.0} ms between keys, {hold:.0} ms held, variation {variation:.2}");
    assert!(
        (0.25..0.9).contains(&variation),
        "coefficient of variation {variation:.2}"
    );
}

#[test]
fn typos_are_rare_and_corrected() {
    let mut noise = noise(14);
    let text = "natural typing with an occasional slip ".repeat(25);
    let strokes = plan_text(
        &text,
        true,
        Keyboard::of("en-US"),
        &Preset::natural(),
        &mut noise,
    );
    let backspaces = strokes
        .iter()
        .filter(|s| s.key == lb_humanize::keyboard::Key::Named("Backspace"))
        .count();
    let letters = text.chars().filter(|c| c.is_alphabetic()).count();
    assert!(backspaces > 0, "some slips");
    assert!(
        backspaces < letters / 10,
        "{backspaces} corrections for {letters} letters"
    );
    let typed: usize = strokes
        .iter()
        .filter(|s| matches!(s.key, lb_humanize::keyboard::Key::Press(_)))
        .count();
    assert_eq!(
        typed - backspaces,
        text.chars().count(),
        "every slip is deleted"
    );
}

#[test]
fn wheel_notches_and_trackpad_deltas_add_up() {
    let mut noise = noise(15);
    let preset = Preset::natural();
    let notches = plan_scroll(1230.0, ScrollDevice::WheelMouse, &preset, &mut noise);
    assert!(notches.iter().all(|(_, delta)| *delta == 100.0));
    assert_eq!(notches.len(), 12);
    let gaps: Vec<f64> = notches.windows(2).map(|w| w[1].0 - w[0].0).collect();
    assert!(
        gaps.iter().all(|gap| (25.0..1200.0).contains(gap)),
        "{gaps:?}"
    );
    let swipe = plan_scroll(-2500.0, ScrollDevice::Trackpad, &preset, &mut noise);
    let total: f64 = swipe.iter().map(|(_, delta)| delta).sum();
    assert!((total + 2500.0).abs() < 1e-9, "{total}");
    assert!(
        swipe
            .iter()
            .all(|(_, delta)| *delta <= 0.0 && delta.abs() < 200.0)
    );
}
