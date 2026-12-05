//! Writer and reader in two processes, and under load in two threads: every frame a reader accepts is whole —
//! never a mix of two frames.

#![cfg(windows)]

use std::process::Command;
use std::time::{Duration, Instant};

use lb_frames::{FrameIn, FrameReader, FrameWriter, Rect};

const RING_VARIABLE: &str = "LB_FRAMES_CHILD_RING";

fn frame_of(number: u64) -> Vec<u8> {
    vec![(number % 251) as u8; 128 * 4 * 64]
}

fn publish(writer: &mut FrameWriter, number: u64) {
    let pixels = frame_of(number);
    let input = FrameIn {
        pixels: &pixels,
        stride: 512,
        dpr_milli: 1000,
        content: Rect {
            x: 0,
            y: 0,
            width: 128,
            height: 64,
        },
        damage: &[],
    };
    writer.publish(&input).expect("publish");
}

/// Whether a read frame is whole: every byte is its number's fill.
fn whole(number: u64, pixels: &[u8]) -> bool {
    let fill = (number % 251) as u8;
    pixels.iter().all(|byte| *byte == fill)
}

/// The child: reads frames of the parent's ring until frame 30, checking each.
#[test]
fn child_reads_frames() {
    let Ok(ring) = std::env::var(RING_VARIABLE) else {
        return;
    };
    let mut reader = FrameReader::open(&ring).expect("child: open");
    reader.register(false).expect("child: register");
    let mut pixels = Vec::new();
    let deadline = Instant::now() + Duration::from_secs(20);
    let mut seen = 0;
    while seen < 30 {
        assert!(Instant::now() < deadline, "child: frames stopped at {seen}");
        reader.wait(Duration::from_millis(200));
        if let Some(frame) = reader.read(&mut pixels) {
            assert!(
                whole(frame.frame, &pixels),
                "child: torn frame {}",
                frame.frame
            );
            seen = frame.frame;
        }
    }
}

#[test]
fn a_reader_in_another_process_gets_whole_frames() {
    let ring = format!("Local\\lb-frames-processes-{}", std::process::id());
    let mut writer = FrameWriter::create(&ring, 128, 64).expect("writer");
    let mut child = Command::new(std::env::current_exe().expect("test binary"))
        .args(["--exact", "child_reads_frames", "--nocapture"])
        .env(RING_VARIABLE, &ring)
        .spawn()
        .expect("child");
    let started = Instant::now();
    let mut number = 0;
    let status = loop {
        if let Some(status) = child.try_wait().expect("child state") {
            break status;
        }
        assert!(
            started.elapsed() < Duration::from_secs(30),
            "the child never finished"
        );
        number += 1;
        publish(&mut writer, number);
        std::thread::sleep(Duration::from_millis(10));
    };
    assert!(status.success(), "the child failed: {status}");
}

#[test]
fn concurrent_reads_never_see_a_torn_frame() {
    let ring = format!("Local\\lb-frames-stress-{}", std::process::id());
    let mut writer = FrameWriter::create(&ring, 128, 64).expect("writer");
    let reader = FrameReader::open(&ring).expect("reader");
    let reading = std::thread::spawn(move || {
        let (mut pixels, mut accepted) = (Vec::new(), 0);
        while accepted < 200 && !reader.closed() {
            if let Some(frame) = reader.read(&mut pixels) {
                assert!(whole(frame.frame, &pixels), "torn frame {}", frame.frame);
                accepted += 1;
            }
        }
        accepted
    });
    for number in 1..=3000 {
        publish(&mut writer, number);
    }
    drop(writer);
    assert!(reading.join().expect("reader") > 0);
}
