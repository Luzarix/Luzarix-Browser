//! A ring becomes a stream: `config` first, then units with consecutive indices from a key frame; a paused stream
//! reads nothing and resumes with a key frame; a replaced ring of another size sends its own `config`.

#![cfg(windows)]

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use lb_encoder::{PumpSettings, StreamMessage, StreamPump};
use lb_frames::{FrameIn, FrameWriter, Rect};

fn name(test: &str) -> String {
    format!("Local\\lb-encoder-{test}-{}", std::process::id())
}

/// Publishes frame `i` (a grey of its own).
fn publish_one(writer: &mut FrameWriter, width: u32, height: u32, i: u32) {
    let content = Rect {
        x: 0,
        y: 0,
        width,
        height,
    };
    let pixels = vec![(i * 7) as u8; (width * height * 4) as usize];
    let frame = FrameIn {
        pixels: &pixels,
        stride: width * 4,
        dpr_milli: 1000,
        content,
        damage: &[],
    };
    writer.publish(&frame).expect("publish");
}

/// Publishes `count` frames at 30 fps.
fn publish(writer: &mut FrameWriter, width: u32, height: u32, count: u32) {
    for i in 0..count {
        publish_one(writer, width, height, i);
        std::thread::sleep(Duration::from_millis(33));
    }
}

/// Publishes frames at 30 fps until the inbox holds `units` units (opening an encoder takes a moment; 10 s at
/// most); returns the messages.
fn publish_until(
    writer: &mut FrameWriter,
    (width, height): (u32, u32),
    inbox: &Inbox,
    units: usize,
) -> Vec<StreamMessage> {
    // Opening a hardware encoder takes 1-2 s on an idle computer and much longer on a busy one (an engine build
    // running beside the tests): the wait ends as soon as the units arrive.
    let deadline = Instant::now() + Duration::from_secs(45);
    let mut i = 0;
    loop {
        let messages = inbox.lock().expect("inbox").clone();
        let count = messages
            .iter()
            .filter(|m| matches!(m, StreamMessage::Unit { .. }))
            .count();
        if count >= units || Instant::now() > deadline {
            return messages;
        }
        publish_one(writer, width, height, i);
        i += 1;
        std::thread::sleep(Duration::from_millis(33));
    }
}

type Inbox = Arc<Mutex<Vec<StreamMessage>>>;

fn start(ring: &str, paused: bool) -> (StreamPump, Inbox) {
    lb_platform::crash_report::install();
    let inbox: Inbox = Arc::default();
    let sink = inbox.clone();
    let settings = PumpSettings {
        ring: ring.to_string(),
        fps: 30,
    };
    let pump = StreamPump::start(settings, paused, move |message| {
        sink.lock().expect("inbox").push(message);
        true
    })
    .expect("pump");
    (pump, inbox)
}

fn configs(messages: &[StreamMessage]) -> Vec<(u32, u32)> {
    messages
        .iter()
        .filter_map(|m| match m {
            StreamMessage::Config(config) => Some((config.width, config.height)),
            StreamMessage::Unit { .. } => None,
        })
        .collect()
}

#[test]
fn a_ring_becomes_a_stream() {
    let ring = name("stream");
    let mut writer = FrameWriter::create(&ring, 320, 240).expect("writer");
    let (pump, inbox) = start(&ring, false);
    let messages = publish_until(&mut writer, (320, 240), &inbox, 20);
    let StreamMessage::Config(config) = &messages[0] else {
        panic!("config first: {:?}", messages.first());
    };
    assert!(config.codec.starts_with("avc1."), "{config:?}");
    assert_eq!((config.width, config.height, config.fps), (320, 240, 30));
    let units: Vec<_> = messages
        .iter()
        .filter_map(|m| match m {
            StreamMessage::Unit { index, unit } => Some((*index, unit.key)),
            StreamMessage::Config(_) => None,
        })
        .collect();
    assert!(units.len() >= 20, "{} units", units.len());
    assert!(units[0].1, "the first unit is a key frame");
    assert!(
        units
            .iter()
            .enumerate()
            .all(|(i, (index, _))| *index as usize == i)
    );
    let totals = pump.stop();
    let sent = inbox
        .lock()
        .expect("inbox")
        .iter()
        .filter(|m| matches!(m, StreamMessage::Unit { .. }))
        .count();
    assert_eq!(
        totals.frames as usize, sent,
        "the totals count every unit sent"
    );
}

#[test]
fn a_paused_stream_reads_nothing_and_resumes_with_a_key_frame() {
    let ring = name("paused");
    let mut writer = FrameWriter::create(&ring, 320, 240).expect("writer");
    let (pump, inbox) = start(&ring, true);
    publish(&mut writer, 320, 240, 10);
    assert_eq!(pump.totals().frames, 0, "paused: nothing encoded");
    pump.set_paused(false);
    let messages = publish_until(&mut writer, (320, 240), &inbox, 5);
    assert!(matches!(
        messages.get(1),
        Some(StreamMessage::Unit { unit, .. }) if unit.key
    ));
}

#[test]
fn a_replaced_ring_of_another_size_sends_its_own_config() {
    let ring = name("resize");
    let mut writer = FrameWriter::create(&ring, 320, 240).expect("writer");
    let (pump, inbox) = start(&ring, false);
    publish_until(&mut writer, (320, 240), &inbox, 3);
    drop(writer);
    std::thread::sleep(Duration::from_millis(500));
    let mut writer = FrameWriter::create(&ring, 640, 480).expect("a ring of the new size");
    let messages = publish_until(&mut writer, (640, 480), &inbox, 10);
    assert_eq!(configs(&messages), [(320, 240), (640, 480)]);
    assert!(!pump.ended(), "{:?}", pump.error());
}
