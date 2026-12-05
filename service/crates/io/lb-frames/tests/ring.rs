//! The ring in one process: the documented byte layout (what an `lfr/1` reader such as the emulator manager's
//! expects), frames with metadata, a frame being overwritten is skipped, consumers register, wake and leave, and take
//! over the entries of ended processes.

#![cfg(windows)]

use std::sync::atomic::Ordering;
use std::time::Duration;

use lb_frames::{FrameIn, FrameReader, FrameWriter, Rect};
use lb_platform::shared::SharedSection;

fn name(test: &str) -> String {
    format!("Local\\lb-frames-{test}-{}", std::process::id())
}

fn rect(x: u32, y: u32, width: u32, height: u32) -> Rect {
    Rect {
        x,
        y,
        width,
        height,
    }
}

fn u32_at(section: &SharedSection, offset: usize) -> u32 {
    section.u32_at(offset).load(Ordering::Acquire)
}

fn u64_at(section: &SharedSection, offset: usize) -> u64 {
    section.u64_at(offset).load(Ordering::Acquire)
}

fn publish(writer: &mut FrameWriter, fill: u8, damage: &[Rect]) -> u64 {
    let pixels = vec![fill; 64 * 4 * 32];
    let input = FrameIn {
        pixels: &pixels,
        stride: 256,
        dpr_milli: 1500,
        content: rect(0, 4, 64, 28),
        damage,
    };
    writer.publish(&input).expect("publish")
}

#[test]
fn the_header_has_the_documented_layout() {
    let ring = name("layout");
    let mut writer = FrameWriter::create(&ring, 64, 32).expect("writer");
    publish(&mut writer, 7, &[rect(1, 2, 3, 4)]);
    let raw = SharedSection::open(&ring).expect("open");
    let mut magic = [0u8; 4];
    raw.read(0, &mut magic);
    assert_eq!(&magic, b"LFR1");
    assert_eq!(u32_at(&raw, 4), 1 | (1 << 16), "major 1, minor 1");
    assert_eq!((u32_at(&raw, 8), u32_at(&raw, 12)), (4096, 3));
    assert_eq!((u64_at(&raw, 16), u64_at(&raw, 24)), (8192, 4096));
    assert_eq!(
        (u32_at(&raw, 32), u32_at(&raw, 36)),
        (std::process::id(), 1)
    );
    assert_eq!(
        (u64_at(&raw, 40), u32_at(&raw, 48), u32_at(&raw, 52)),
        (1, 1, 0)
    );
    let slot = 128 + 64;
    assert_eq!(
        (u64_at(&raw, slot), u64_at(&raw, slot + 8)),
        (2, 1),
        "seq even, frame 1"
    );
    assert_eq!((u32_at(&raw, slot + 24), u32_at(&raw, slot + 28)), (64, 32));
    assert_eq!(
        (u32_at(&raw, slot + 32), u32_at(&raw, slot + 36)),
        (256, u32::from_le_bytes(*b"XR24"))
    );
    assert_eq!(u32_at(&raw, slot + 40), 0, "lfr 1.1: no texture");
    let meta = 512 + 256;
    assert_eq!(
        (
            u64_at(&raw, meta),
            u32_at(&raw, meta + 8),
            u32_at(&raw, meta + 12)
        ),
        (1, 1500, 1)
    );
    assert_eq!(
        (u32_at(&raw, meta + 20), u32_at(&raw, meta + 28)),
        (4, 28),
        "content y and height"
    );
    assert_eq!(u32_at(&raw, meta + 32 + 8), 3, "damage width");
    let mut pixel = [0u8; 4];
    raw.read(4096 + 8192, &mut pixel);
    assert_eq!(pixel, [7; 4], "slot 1's pixels");
}

#[test]
fn frames_arrive_with_their_metadata() {
    let ring = name("roundtrip");
    let mut writer = FrameWriter::create(&ring, 64, 32).expect("writer");
    let reader = FrameReader::open(&ring).expect("reader");
    let mut pixels = Vec::new();
    assert!(
        reader.read(&mut pixels).is_none(),
        "nothing before the first frame"
    );
    let many: Vec<Rect> = (0..10).map(|n| rect(n, n, 2, 2)).collect();
    for (fill, damage) in [(1u8, vec![rect(0, 0, 8, 8)]), (2, many)] {
        let number = publish(&mut writer, fill, &damage);
        let frame = reader.read(&mut pixels).expect("frame");
        assert_eq!(
            (frame.frame, frame.width, frame.height, frame.stride),
            (number, 64, 32, 256)
        );
        assert!(pixels.iter().all(|byte| *byte == fill));
        assert_eq!((frame.dpr_milli, frame.content), (1500, rect(0, 4, 64, 28)));
        let expected = if damage.len() > 8 {
            vec![rect(0, 0, 11, 11)]
        } else {
            damage
        };
        assert_eq!(frame.damage, expected);
    }
    let padded = vec![9u8; 300 * 32];
    let wide = FrameIn {
        pixels: &padded,
        stride: 300,
        dpr_milli: 1000,
        content: rect(0, 0, 64, 32),
        damage: &[],
    };
    writer.publish(&wide).expect("padded rows");
    assert!(reader.read(&mut pixels).is_some_and(|f| f.stride == 256));
    assert!(
        writer
            .publish(&FrameIn {
                pixels: &padded[..100],
                ..wide
            })
            .is_err()
    );
    drop(writer);
    assert!(reader.closed());
}

#[test]
fn a_frame_being_written_is_skipped() {
    let ring = name("torn");
    let mut writer = FrameWriter::create(&ring, 64, 32).expect("writer");
    let reader = FrameReader::open(&ring).expect("reader");
    publish(&mut writer, 3, &[]);
    let raw = SharedSection::open(&ring).expect("open");
    let latest = u32_at(&raw, 48) as usize;
    let seq = raw.u64_at(128 + latest * 64);
    let even = seq.load(Ordering::Acquire);
    seq.store(even + 1, Ordering::Release);
    let mut pixels = Vec::new();
    assert!(
        reader.read(&mut pixels).is_none(),
        "odd sequence: being written"
    );
    seq.store(even, Ordering::Release);
    assert!(reader.read(&mut pixels).is_some());
}

#[test]
fn consumers_register_are_woken_and_leave() {
    let ring = name("consumers");
    let mut writer = FrameWriter::create(&ring, 64, 32).expect("writer");
    let raw = SharedSection::open(&ring).expect("open");
    let mut pixels_reader = FrameReader::open(&ring).expect("reader");
    pixels_reader.register(false).expect("register");
    let mut texture_reader = FrameReader::open(&ring).expect("reader");
    texture_reader.register(true).expect("register");
    let pid = u64::from(std::process::id());
    assert_eq!((u64_at(&raw, 64), u64_at(&raw, 72)), (pid, pid | (1 << 32)));
    publish(&mut writer, 1, &[]);
    assert!(
        pixels_reader.wait(Duration::from_secs(2)),
        "woken by the frame"
    );
    assert!(texture_reader.wait(Duration::from_secs(2)));
    drop(texture_reader);
    assert_eq!(u64_at(&raw, 72), 0, "the entry is given back");
    let mut others: Vec<FrameReader> = (0..7)
        .map(|_| FrameReader::open(&ring).expect("reader"))
        .collect();
    for reader in &mut others {
        reader.register(false).expect("a free entry");
    }
    let mut ninth = FrameReader::open(&ring).expect("reader");
    assert!(matches!(
        ninth.register(false),
        Err(lb_frames::FrameError::Full)
    ));
}

#[test]
fn the_entry_of_an_ended_consumer_is_taken_over() {
    let ring = name("takeover");
    let _writer = FrameWriter::create(&ring, 64, 32).expect("writer");
    let raw = SharedSection::open(&ring).expect("open");
    let mut ended = std::process::Command::new("cmd")
        .args(["/c", "exit"])
        .spawn()
        .expect("a short process");
    let ended_pid = u64::from(ended.id());
    ended.wait().expect("it ends");
    for index in 0..8 {
        raw.u64_at(64 + index * 8)
            .store(ended_pid, Ordering::Release);
    }
    let mut reader = FrameReader::open(&ring).expect("reader");
    reader.register(false).expect("an ended consumer's entry");
    assert_eq!(u64_at(&raw, 64), u64::from(std::process::id()));
}
