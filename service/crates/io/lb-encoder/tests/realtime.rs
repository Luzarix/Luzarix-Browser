//! The real-time measure of WU-B4-05: a 1080p ring at 30 fps for 10 s through the host's encoder, counted after the
//! encoder is open (opening takes about a second). Timing depends on the machine and its load, so it runs on demand:
//! `cargo test -p lb-encoder --release --test realtime -- --ignored --nocapture`.

#![cfg(windows)]

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use lb_encoder::{PumpSettings, StreamMessage, StreamPump};
use lb_frames::{FrameIn, FrameWriter, Rect};

const WIDTH: u32 = 1920;
const HEIGHT: u32 = 1080;
const FRAMES: u32 = 300;

/// Writes 1080p frames at 30 fps; a moving bar keeps each one different.
struct Source {
    writer: FrameWriter,
    pixels: Vec<u8>,
    count: u32,
}

impl Source {
    fn publish(&mut self) {
        let stride = (WIDTH * 4) as usize;
        let column = (self.count * 16 % WIDTH) as usize;
        for row in 0..HEIGHT as usize {
            let at = row * stride + column * 4;
            self.pixels[at..at + 64].fill(self.count as u8);
        }
        let frame = FrameIn {
            pixels: &self.pixels,
            stride: WIDTH * 4,
            dpr_milli: 1000,
            content: Rect {
                x: 0,
                y: 0,
                width: WIDTH,
                height: HEIGHT,
            },
            damage: &[],
        };
        self.writer.publish(&frame).expect("publish");
        self.count += 1;
    }

    /// Publishes `frames` frames at 30 fps, or until `stop` says so.
    fn run(&mut self, frames: u32, stop: impl Fn() -> bool) {
        let start = Instant::now();
        for i in 0..frames {
            if stop() {
                return;
            }
            self.publish();
            let due = start + Duration::from_millis(u64::from(i + 1) * 1000 / 30);
            std::thread::sleep(due.saturating_duration_since(Instant::now()));
        }
    }
}

#[test]
#[ignore = "a timing measure: run on demand in release"]
fn full_hd_at_30_fps_encodes_in_real_time() {
    let ring = format!("Local\\lb-encoder-realtime-{}", std::process::id());
    let writer = FrameWriter::create(&ring, WIDTH, HEIGHT).expect("writer");
    let mut source = Source {
        writer,
        pixels: vec![0u8; (WIDTH * HEIGHT * 4) as usize],
        count: 0,
    };
    let units = Arc::new(AtomicU64::new(0));
    let encoder = Arc::new(Mutex::new(String::new()));
    let (counter, name) = (units.clone(), encoder.clone());
    let pump = StreamPump::start(PumpSettings { ring, fps: 30 }, false, move |message| {
        match message {
            StreamMessage::Config(config) => *name.lock().expect("name") = config.encoder,
            StreamMessage::Unit { .. } => {
                counter.fetch_add(1, Ordering::AcqRel);
            }
        }
        true
    })
    .expect("pump");
    source.run(150, || units.load(Ordering::Acquire) > 0);
    let before = pump.totals();
    let start = Instant::now();
    source.run(FRAMES, || false);
    std::thread::sleep(Duration::from_millis(300));
    let after = pump.stop();
    let (frames, bytes) = (after.frames - before.frames, after.bytes - before.bytes);
    let elapsed = start.elapsed().as_secs_f64();
    println!(
        "1080p30 ({}): {frames} units for {FRAMES} frames in {elapsed:.1} s, {:.2} Mbit/s",
        encoder.lock().expect("name"),
        bytes as f64 * 8.0 / elapsed / 1e6,
    );
    assert!(
        frames >= u64::from(FRAMES) * 95 / 100,
        "{frames} of {FRAMES}"
    );
}
