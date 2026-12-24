//! Test frames of `frames.open`: a real ring (`lb-frames`) with a bar moving across a grey page, published at the
//! delivery's frame rate until `frames.close` — so the service's readers and its stream encoder have something to
//! read. 640 × 360 unless `max_size` asks for less.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use lb_frames::{FrameIn, FrameWriter, Rect};

/// Size of the fake page's frames.
const WIDTH: u32 = 640;
const HEIGHT: u32 = 360;

/// A ring being written.
#[derive(Debug)]
pub struct FrameSource {
    /// The delivery's id.
    pub id: String,
    /// The ring's name.
    pub name: String,
    /// Frame size.
    pub width: u32,
    /// Frame size.
    pub height: u32,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl FrameSource {
    /// Creates ring `id` for frames fitting `max` (width, height) and starts publishing at `fps`.
    pub fn start(id: String, max: Option<(u32, u32)>, fps: u32) -> Result<FrameSource, String> {
        let (width, height) = max.map_or((WIDTH, HEIGHT), |(w, h)| (w.min(WIDTH), h.min(HEIGHT)));
        let name = format!(
            "Local\\luzarix-browser-frames-fake-{}-{id}",
            std::process::id()
        );
        let mut writer = FrameWriter::create(&name, width, height).map_err(|e| e.to_string())?;
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let period = Duration::from_secs(1) / fps.clamp(1, 60);
        let thread = std::thread::spawn(move || publish(&mut writer, width, height, period, &flag));
        Ok(FrameSource {
            id,
            name,
            width,
            height,
            stop,
            thread: Some(thread),
        })
    }
}

impl Drop for FrameSource {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(thread) = self.thread.take() {
            thread.thread().unpark();
            let _ = thread.join();
        }
    }
}

fn publish(writer: &mut FrameWriter, width: u32, height: u32, period: Duration, stop: &AtomicBool) {
    let stride = width * 4;
    let mut pixels = vec![0x80u8; (stride * height) as usize];
    let bar = (width / 16).max(2);
    let start = Instant::now();
    let mut frame = 0u32;
    while !stop.load(Ordering::Acquire) {
        let x = frame * 4 % width;
        let previous = (x + width - 4) % width;
        paint(
            &mut pixels,
            stride,
            previous,
            bar.min(width - previous),
            0x80,
        );
        paint(&mut pixels, stride, x, bar.min(width - x), 0xe0);
        let content = Rect {
            x: 0,
            y: 0,
            width,
            height,
        };
        let input = FrameIn {
            pixels: &pixels,
            stride,
            dpr_milli: 1000,
            content,
            damage: &[],
        };
        if writer.publish(&input).is_err() {
            return;
        }
        frame += 1;
        wait_until(start + period * frame, stop);
    }
}

/// Sleeps until `due`, or until the delivery is closed (its owner unparks the thread).
fn wait_until(due: Instant, stop: &AtomicBool) {
    while !stop.load(Ordering::Acquire) {
        let left = due.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return;
        }
        std::thread::park_timeout(left);
    }
}

/// Fills columns `x .. x + width` of every row with `value`.
fn paint(pixels: &mut [u8], stride: u32, x: u32, width: u32, value: u8) {
    for row in pixels.chunks_exact_mut(stride as usize) {
        row[(x * 4) as usize..((x + width) * 4) as usize].fill(value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_delivery_of_one_frame_a_second_ends_at_once() {
        let source = FrameSource::start("ends-at-once".into(), Some((64, 36)), 1).expect("ring");
        std::thread::sleep(Duration::from_millis(100));
        let asked = Instant::now();
        drop(source);
        assert!(asked.elapsed() < Duration::from_millis(500));
    }
}
