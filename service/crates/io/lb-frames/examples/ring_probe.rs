//! Reads a frame ring for a while and reports what arrived: frames, their size, and the delivery latency (reader
//! time on wake minus the frame's `time_us`, both on the host monotonic clock). Optionally keeps the last frame as a
//! BMP picture. Used to measure an engine's capture (spike A-02) without the service.
//!
//! ```text
//! cargo run -p lb-frames --example ring_probe -- "Local\luzarix-browser-frames-a02" 10 [last.bmp]
//! ```

use std::time::{Duration, Instant};

use lb_frames::{Frame, FrameReader};
use lb_platform::shared::monotonic_us;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let Some(name) = args.get(1) else {
        eprintln!("usage: ring_probe <ring name> [seconds] [last.bmp]");
        std::process::exit(2);
    };
    let seconds: u64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(10);
    let picture = args.get(3);
    let deadline = Instant::now() + Duration::from_secs(seconds);

    let reader = open(name, deadline);

    let mut pixels = Vec::new();
    let mut latencies_us = Vec::new();
    let mut first_time_us = None;
    let mut last: Option<Frame> = None;
    let mut skipped = 0u64;
    while Instant::now() < deadline {
        if !reader.wait(Duration::from_millis(200)) {
            continue;
        }
        let now = monotonic_us();
        match reader.read(&mut pixels) {
            Some(frame) => {
                if last
                    .as_ref()
                    .is_none_or(|previous| previous.frame != frame.frame)
                {
                    latencies_us.push(now.saturating_sub(frame.time_us));
                    first_time_us.get_or_insert(frame.time_us);
                }
                last = Some(frame);
            }
            None => skipped += 1,
        }
    }
    if let (Some(path), Some(frame)) = (picture, &last) {
        std::fs::write(path, bmp(frame, &pixels)).expect("write the picture");
    }
    // The rate between the first and the last frame read, so time before the first frame does not count.
    let span_us = match (first_time_us, &last) {
        (Some(first), Some(frame)) => frame.time_us.saturating_sub(first),
        _ => 0,
    };
    report(&latencies_us, last.as_ref(), skipped, span_us);
}

/// Opens the ring (it may appear a little later) and registers as a pixel consumer; exits on failure.
fn open(name: &str, deadline: Instant) -> FrameReader {
    let mut reader = loop {
        match FrameReader::open(name) {
            Ok(reader) => break reader,
            Err(_) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(50)),
            Err(problem) => {
                println!("{{\"error\": \"{problem}\"}}");
                std::process::exit(1);
            }
        }
    };
    reader.register(false).expect("register as a consumer");
    reader
}

fn report(latencies_us: &[u64], last: Option<&Frame>, skipped: u64, span_us: u64) {
    let mut sorted = latencies_us.to_vec();
    sorted.sort_unstable();
    let at = |q: f64| {
        sorted
            .get(((sorted.len() as f64 - 1.0) * q).round() as usize)
            .copied()
            .unwrap_or(0) as f64
            / 1000.0
    };
    let (width, height, dpr, damage) = last.map_or((0, 0, 0, 0), |f| {
        (f.width, f.height, f.dpr_milli, f.damage.len())
    });
    println!(
        "{{\"frames\": {}, \"fps\": {:.1}, \"latency_ms\": {{\"p50\": {:.2}, \"p95\": {:.2}, \"max\": {:.2}}}, \
         \"width\": {width}, \"height\": {height}, \"dpr_milli\": {dpr}, \"last_damage_rects\": {damage}, \
         \"skipped\": {skipped}}}",
        sorted.len(),
        if span_us > 0 {
            (sorted.len() as f64 - 1.0) * 1e6 / span_us as f64
        } else {
            0.0
        },
        at(0.5),
        at(0.95),
        at(1.0),
    );
}

/// A bottom-up 32-bit BMP of a BGRX frame.
fn bmp(frame: &Frame, pixels: &[u8]) -> Vec<u8> {
    let row = frame.width as usize * 4;
    let size = row * frame.height as usize;
    let mut out = Vec::with_capacity(54 + size);
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&((54 + size) as u32).to_le_bytes());
    out.extend_from_slice(&[0; 4]);
    out.extend_from_slice(&54u32.to_le_bytes());
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&frame.width.to_le_bytes());
    out.extend_from_slice(&frame.height.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&32u16.to_le_bytes());
    out.extend_from_slice(&[0; 24]);
    for line in (0..frame.height as usize).rev() {
        let start = line * frame.stride as usize;
        out.extend_from_slice(&pixels[start..start + row]);
    }
    out
}
