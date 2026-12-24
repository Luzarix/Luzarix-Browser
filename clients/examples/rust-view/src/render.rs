//! The render thread: waits for each new picture of the page and presents it in the screen window — from the shared
//! GPU textures when the ring has them, else from its shared memory. A ring that closes (the page changed size) is
//! opened again under its name.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use luzarix_browser::frames::{Frame, FrameReader, SharedTextures};
use luzarix_browser::screen::{HostHandle, Presenter};
use luzarix_browser::view::Geometry;

/// How long one wait lasts before the stop flag is looked at again.
const WAIT: Duration = Duration::from_millis(100);

/// What is drawn, and where.
#[derive(Debug)]
pub(crate) struct Source {
    /// The screen window.
    pub(crate) screen: isize,
    /// The ring's name.
    pub(crate) ring: String,
    /// Whether the delivery is one of textures.
    pub(crate) textures: bool,
    /// Kept up to date for the input.
    pub(crate) geometry: Arc<Mutex<Geometry>>,
    /// The window around the screen, told of size changes.
    pub(crate) host: HostHandle,
}

/// A running render thread.
pub(crate) struct Render {
    stop: Arc<AtomicBool>,
    thread: JoinHandle<String>,
}

impl Render {
    pub(crate) fn start(source: Source) -> std::io::Result<Render> {
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let thread = thread::Builder::new()
            .name("render".into())
            .spawn(move || run(source, &flag))?;
        Ok(Render { stop, thread })
    }

    /// Stops drawing and says what was drawn; the window may be destroyed afterwards.
    pub(crate) fn stop(self) -> String {
        self.stop.store(true, Ordering::Release);
        self.thread
            .join()
            .unwrap_or_else(|_| "the render thread failed".into())
    }
}

/// How the pictures of one opening of the ring reach the window.
enum Drawing {
    Textures(SharedTextures, Presenter),
    Memory(Vec<u8>, Presenter),
}

impl Drawing {
    /// Draws the newest frame; `None` when there was none to take.
    fn draw(&mut self, reader: &FrameReader) -> Option<Frame> {
        match self {
            Self::Textures(textures, presenter) => {
                let frame = reader.read_entry()?;
                let index = frame.texture.checked_sub(1)?;
                textures.queue_wait(frame.fence_value).ok()?;
                let texture = textures.texture(index as usize)?;
                presenter.present_texture(texture).ok()?;
                Some(frame)
            }
            Self::Memory(pixels, presenter) => {
                let frame = reader.read(pixels)?;
                presenter
                    .present(pixels, frame.width, frame.height, frame.stride)
                    .ok()?;
                Some(frame)
            }
        }
    }

    fn name(&self) -> &'static str {
        match self {
            Self::Textures(..) => "shared textures",
            Self::Memory(..) => "shared memory",
        }
    }
}

fn run(mut source: Source, stop: &AtomicBool) -> String {
    let (mut drawn, mut way) = (0u64, "nothing");
    while !stop.load(Ordering::Acquire) {
        let Ok(mut reader) = FrameReader::open(&source.ring) else {
            thread::sleep(WAIT);
            continue;
        };
        // A texture consumer gets no pixels, so the entry says which it is.
        let _ = reader.register(source.textures);
        while reader.published() == 0 && !reader.closed() && !stop.load(Ordering::Acquire) {
            reader.wait(WAIT);
        }
        if reader.published() == 0 {
            continue;
        }
        let drawing = match drawing(&source, &reader) {
            Ok(Some(drawing)) => drawing,
            Ok(None) => {
                // No textures to read: open again as a consumer of pixels.
                source.textures = false;
                continue;
            }
            Err(error) => return format!("cannot draw: {error}"),
        };
        way = drawing.name();
        drawn += follow(&source, &reader, drawing, stop);
        // The ring closed: its successor of the same name takes a moment.
        thread::sleep(WAIT);
    }
    format!("frames drawn: {drawn} (from {way})")
}

/// The way to draw this ring; `None` when textures were asked for and cannot be had.
fn drawing(source: &Source, reader: &FrameReader) -> Result<Option<Drawing>, String> {
    if !source.textures {
        let presenter = Presenter::new(source.screen)?;
        return Ok(Some(Drawing::Memory(Vec::new(), presenter)));
    }
    let Some(block) = reader.textures() else {
        return Ok(None);
    };
    match SharedTextures::open(&source.ring, block.adapter_luid, block.count) {
        Ok(textures) => {
            let presenter = Presenter::with_device(source.screen, textures.device())?;
            Ok(Some(Drawing::Textures(textures, presenter)))
        }
        Err(error) => {
            eprintln!("rust-view: using shared memory: {error}");
            Ok(None)
        }
    }
}

/// Draws frames until the ring closes or the thread is stopped; returns how many.
fn follow(source: &Source, reader: &FrameReader, mut drawing: Drawing, stop: &AtomicBool) -> u64 {
    let (mut shown, mut drawn, mut size) = (0, 0, (0, 0));
    while !stop.load(Ordering::Acquire) && !reader.closed() {
        let published = reader.published();
        if published == shown {
            reader.wait(WAIT);
            continue;
        }
        let Some(frame) = drawing.draw(reader) else {
            reader.wait(WAIT);
            continue;
        };
        shown = published;
        drawn += 1;
        if let Ok(mut geometry) = source.geometry.lock() {
            geometry.show(&frame);
        }
        if size != (frame.width, frame.height) {
            size = (frame.width, frame.height);
            source.host.content(frame.width, frame.height);
        }
    }
    drawn
}
