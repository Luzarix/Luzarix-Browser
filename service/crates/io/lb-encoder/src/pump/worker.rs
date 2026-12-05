//! The thread of a stream: waits for frames, keeps to the frame rate, reopens a replaced ring, encodes and sends.

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use lb_frames::{Frame, FrameReader};

use super::{PumpSettings, Shared, open_reader};
use crate::annexb;
use crate::convert::bgrx_to_nv12;
use crate::encoder::{EncodedUnit, EncoderSettings, VideoEncoder};
use crate::error::EncoderError;
use crate::packetizer::{HEADER, StreamConfig, StreamMessage};

/// How long the thread sleeps when there is nothing to do (it wakes at once on a frame).
const IDLE_WAIT: Duration = Duration::from_millis(100);
/// How long a closed ring may take to come back.
const REOPEN_WAIT: Duration = Duration::from_secs(5);

pub(super) struct Worker<S> {
    settings: PumpSettings,
    period: Duration,
    reader: Option<FrameReader>,
    shared: Arc<Shared>,
    sink: S,
    encoder: Option<VideoEncoder>,
    size: (u32, u32),
    config_sent: bool,
    /// Number of the newest frame read.
    last: u64,
    next_due: Instant,
    /// Capture time of the first frame: unit times count from it.
    origin: Option<u64>,
    pixels: Vec<u8>,
    nv12: Vec<u8>,
}

impl<S: FnMut(StreamMessage) -> bool> Worker<S> {
    pub(super) fn new(
        settings: PumpSettings,
        reader: FrameReader,
        shared: Arc<Shared>,
        sink: S,
    ) -> Worker<S> {
        Worker {
            period: Duration::from_secs(1) / settings.fps.max(1),
            settings,
            reader: Some(reader),
            shared,
            sink,
            encoder: None,
            size: (0, 0),
            config_sent: false,
            last: 0,
            next_due: Instant::now(),
            origin: None,
            pixels: Vec::new(),
            nv12: Vec::new(),
        }
    }

    pub(super) fn run(mut self) {
        crate::priority::raise_current_thread();
        while !self.shared.stop.load(Ordering::Acquire) {
            match self.step() {
                Ok(true) => {}
                Ok(false) => break,
                Err(e) => {
                    if let Ok(mut error) = self.shared.error.lock() {
                        *error = Some(e.to_string());
                    }
                    break;
                }
            }
        }
        // The sink goes first (a viewers' channel closes at once), the encoder after the stream counts as ended.
        let Worker {
            sink,
            encoder,
            shared,
            ..
        } = self;
        {
            let _closed = sink;
        }
        shared.ended.store(true, Ordering::Release);
        let _released_last = encoder;
    }

    /// One turn; false ends the stream.
    fn step(&mut self) -> Result<bool, EncoderError> {
        let Some(reader) = self.reader.as_ref().filter(|reader| !reader.closed()) else {
            return Ok(self.reopen());
        };
        if self.shared.paused.load(Ordering::Acquire) || reader.published() == self.last {
            reader.wait(IDLE_WAIT);
            return Ok(true);
        }
        let now = Instant::now();
        if now < self.next_due {
            std::thread::sleep(self.next_due - now);
        }
        let Some(frame) = reader.read(&mut self.pixels) else {
            std::thread::sleep(Duration::from_millis(1));
            return Ok(true);
        };
        self.last = frame.frame;
        // The engine already delivers at most the stream's rate (`frames.open` gets it): this only guards against a
        // faster writer, with room for jitter so a writer at the same rate loses no frame.
        self.next_due = Instant::now() + self.period * 3 / 4;
        self.encode(&frame)
    }

    /// Waits for the ring of the same name; false when it does not come back.
    fn reopen(&mut self) -> bool {
        // Our handle would keep the old section alive and hand it to the writer again.
        self.reader = None;
        let deadline = Instant::now() + REOPEN_WAIT;
        while !self.shared.stop.load(Ordering::Acquire) && Instant::now() < deadline {
            match open_reader(&self.settings.ring) {
                Ok(reader) if !reader.closed() => {
                    (self.reader, self.last) = (Some(reader), 0);
                    return true;
                }
                _ => std::thread::sleep(Duration::from_millis(50)),
            }
        }
        false
    }

    fn encode(&mut self, frame: &Frame) -> Result<bool, EncoderError> {
        let (width, height) = (frame.width & !1, frame.height & !1);
        if width == 0 || height == 0 {
            return Ok(true);
        }
        if self.encoder.is_none() || self.size != (width, height) {
            let settings = EncoderSettings::for_size(width, height, self.settings.fps);
            self.encoder = Some(VideoEncoder::open(settings)?);
            (self.size, self.config_sent) = ((width, height), false);
        }
        let Some(encoder) = self.encoder.as_mut() else {
            return Ok(true);
        };
        bgrx_to_nv12(
            &self.pixels,
            width as usize,
            height as usize,
            frame.stride as usize,
            &mut self.nv12,
        );
        let origin = *self.origin.get_or_insert(frame.time_us);
        let key = !self.config_sent || self.shared.key.swap(false, Ordering::AcqRel);
        let units = encoder.encode(&self.nv12, frame.time_us.saturating_sub(origin), key)?;
        Ok(units.into_iter().all(|unit| self.send(unit)))
    }

    /// Sends a unit, the `config` first when it is due; false when the sink refused.
    fn send(&mut self, unit: EncodedUnit) -> bool {
        if !self.config_sent {
            let Some(codec) = annexb::codec_string(&unit.data) else {
                // A decoder starts at a key frame with its parameter sets: wait for one.
                self.shared.key.store(true, Ordering::Release);
                return true;
            };
            let Some(encoder) = &self.encoder else {
                return true;
            };
            let config = StreamConfig {
                kind: "config".into(),
                codec,
                width: self.size.0,
                height: self.size.1,
                fps: self.settings.fps,
                encoder: encoder.name().to_string(),
                hardware: encoder.hardware(),
            };
            if !(self.sink)(StreamMessage::Config(config)) {
                return false;
            }
            self.config_sent = true;
        }
        let bytes = (HEADER + unit.data.len()) as u64;
        let index = self.shared.frames.load(Ordering::Acquire) as u32;
        if !(self.sink)(StreamMessage::Unit { index, unit }) {
            return false;
        }
        self.shared.frames.fetch_add(1, Ordering::AcqRel);
        self.shared.bytes.fetch_add(bytes, Ordering::AcqRel);
        true
    }
}
