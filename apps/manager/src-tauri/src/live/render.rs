//! The render thread of a live view: opens the page's frame ring, waits for each new frame and presents it in the
//! screen window. A ring that closes (the page changed size or was replaced) is opened again under its name.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use lb_frames::{Frame, FrameReader};
use lb_screen::Presenter;

use super::mapping::Geometry;

/// How long one wait for a frame lasts before the stop flag is looked at again.
const WAIT: Duration = Duration::from_millis(100);

/// A running render thread; stopping joins it.
#[derive(Debug)]
pub(super) struct Render {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Render {
    /// Draws the ring `ring` into the window `hwnd`; every frame updates `geometry` for the input.
    pub(super) fn start(
        hwnd: isize,
        ring: String,
        geometry: Arc<Mutex<Geometry>>,
    ) -> std::io::Result<Render> {
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let thread = thread::Builder::new()
            .name("live-render".into())
            .spawn(move || run(hwnd, &ring, &geometry, &flag))?;
        Ok(Render {
            stop,
            thread: Some(thread),
        })
    }

    /// Stops drawing; the window may be destroyed afterwards.
    pub(super) fn stop(mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn run(hwnd: isize, ring: &str, geometry: &Mutex<Geometry>, stop: &AtomicBool) {
    let mut presenter = match Presenter::new(hwnd) {
        Ok(presenter) => presenter,
        Err(error) => {
            eprintln!("live view: no presenter: {error}");
            return;
        }
    };
    let mut pixels = Vec::new();
    while !stop.load(Ordering::Acquire) {
        let Ok(mut reader) = FrameReader::open(ring) else {
            thread::sleep(WAIT);
            continue;
        };
        let _ = reader.register(false);
        let mut shown = 0;
        while !stop.load(Ordering::Acquire) && !reader.closed() {
            reader.wait(WAIT);
            if reader.published() == shown {
                continue;
            }
            if let Some(frame) = reader.read(&mut pixels) {
                shown = reader.published();
                remember(geometry, &frame);
                let _ = presenter.present(&pixels, frame.width, frame.height, frame.stride);
            }
        }
    }
}

fn remember(geometry: &Mutex<Geometry>, frame: &Frame) {
    if let Ok(mut current) = geometry.lock() {
        current.frame = (frame.width, frame.height);
        current.content = (
            frame.content.x,
            frame.content.y,
            frame.content.width,
            frame.content.height,
        );
        current.dpr_milli = frame.dpr_milli;
    }
}
