//! The pump of a stream: a thread that reads the newest frame of a ring, at most at the stream's frame rate,
//! encodes it and hands the messages to a sink. Nothing is read or encoded while the stream is paused (no viewer)
//! or the ring publishes nothing new (a still page). A closed ring is reopened by name (its writer replaces it on a
//! size change); a new size reopens the encoder and sends a new `config`.

mod worker;

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use lb_frames::FrameReader;

use crate::error::EncoderError;
use crate::packetizer::StreamMessage;
use worker::Worker;

/// How long [`StreamPump::stop`] waits for the thread's loop to end.
const STOP_WAIT: Duration = Duration::from_secs(3);

/// What to stream.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PumpSettings {
    /// Name of the ring (`frames.open`).
    pub ring: String,
    /// Frames per second at most.
    pub fps: u32,
}

/// What a stream has sent.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Totals {
    /// Access units.
    pub frames: u64,
    /// Bytes of the messages of the units.
    pub bytes: u64,
}

/// State shared by the handle and the thread.
#[derive(Debug, Default)]
struct Shared {
    stop: AtomicBool,
    paused: AtomicBool,
    key: AtomicBool,
    ended: AtomicBool,
    frames: AtomicU64,
    bytes: AtomicU64,
    error: Mutex<Option<String>>,
}

/// A running stream, shareable between its owner and its viewers; dropping it stops the thread.
#[derive(Debug)]
pub struct StreamPump {
    shared: Arc<Shared>,
}

impl StreamPump {
    /// Opens the ring and starts the thread; `paused` streams wait for [`StreamPump::set_paused`]. The sink gets
    /// every message; returning false ends the stream.
    pub fn start<S>(
        settings: PumpSettings,
        paused: bool,
        sink: S,
    ) -> Result<StreamPump, EncoderError>
    where
        S: FnMut(StreamMessage) -> bool + Send + 'static,
    {
        let reader = open_reader(&settings.ring)?;
        let shared = Arc::new(Shared::default());
        shared.paused.store(paused, Ordering::Release);
        let state = shared.clone();
        // The encoder's COM objects stay on the thread that makes them: the worker is built there.
        std::thread::Builder::new()
            .name("lb-stream".into())
            .spawn(move || Worker::new(settings, reader, state, sink).run())
            .map_err(|e| EncoderError::Media(format!("stream thread: {e}")))?;
        Ok(StreamPump { shared })
    }

    /// Pauses or resumes reading; a resumed stream starts with a key frame.
    pub fn set_paused(&self, paused: bool) {
        if self.shared.paused.swap(paused, Ordering::AcqRel) && !paused {
            self.request_key_frame();
        }
    }

    /// Makes the next frame a key frame (a viewer joined).
    pub fn request_key_frame(&self) {
        self.shared.key.store(true, Ordering::Release);
    }

    /// What was sent so far.
    pub fn totals(&self) -> Totals {
        Totals {
            frames: self.shared.frames.load(Ordering::Acquire),
            bytes: self.shared.bytes.load(Ordering::Acquire),
        }
    }

    /// Whether the stream ended by itself (ring gone, sink refused, encoder failed).
    pub fn ended(&self) -> bool {
        self.shared.ended.load(Ordering::Acquire)
    }

    /// Why the stream ended, when it failed.
    pub fn error(&self) -> Option<String> {
        self.shared
            .error
            .lock()
            .ok()
            .and_then(|error| error.clone())
    }

    /// Stops the stream: waits until its loop has ended and the sink is gone; returns what was sent. Releasing a
    /// hardware encoder can take the driver seconds (NVIDIA): the thread finishes that alone.
    pub fn stop(&self) -> Totals {
        self.shared.stop.store(true, Ordering::Release);
        let deadline = Instant::now() + STOP_WAIT;
        while !self.ended() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(5));
        }
        self.totals()
    }
}

impl Drop for StreamPump {
    fn drop(&mut self) {
        self.stop();
    }
}

fn open_reader(ring: &str) -> Result<FrameReader, EncoderError> {
    let mut reader = FrameReader::open(ring)?;
    reader.register(false)?;
    Ok(reader)
}
