//! Reads the GPU textures of a frame ring for a while (`lfr` 1.1) as a texture consumer and reports what arrived:
//! frames, how many carried no pixels, and the delivery latency (the CPU sees the frame's fence reached, minus the
//! frame's `time_us`, both on the host monotonic clock). Optionally keeps the last frame, read back from its texture,
//! as a BMP picture. Used to measure an engine's texture export (spike A-02) without the service.
//!
//! ```text
//! cargo run -p lb-encoder --example texture_probe -- "Local\luzarix-browser-frames-a02" 10 [last.bmp]
//! ```

#[cfg(windows)]
fn main() {
    probe::run();
}

#[cfg(not(windows))]
fn main() {
    eprintln!("texture frames are Windows-only until stage E");
}

#[cfg(windows)]
mod probe {
    use std::time::{Duration, Instant};

    use lb_encoder::textures::SharedTextures;
    use lb_frames::FrameReader;
    use lb_platform::shared::monotonic_us;

    pub(crate) fn run() {
        let args: Vec<String> = std::env::args().collect();
        let name = args.get(1).cloned().unwrap_or_default();
        let seconds: u64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(10);
        let deadline = Instant::now() + Duration::from_secs(seconds);
        let (reader, textures) = open(&name, deadline);
        let (mut latencies_us, mut texture_only) = (Vec::new(), 0u64);
        // Frame number, texture index and fence value of the newest frame seen.
        let mut last: Option<(u64, usize, u64)> = None;
        while Instant::now() < deadline {
            if !reader.wait(Duration::from_millis(200)) {
                continue;
            }
            let Some(frame) = reader.read_entry() else {
                continue;
            };
            if frame.texture == 0 || last.is_some_and(|(number, _, _)| number == frame.frame) {
                continue;
            }
            if textures.wait(frame.fence_value, Duration::from_millis(500)) {
                latencies_us.push(monotonic_us().saturating_sub(frame.time_us));
            }
            texture_only += u64::from(frame.stride == 0);
            last = Some((frame.frame, (frame.texture - 1) as usize, frame.fence_value));
        }
        let picture = match (args.get(3), last) {
            (Some(path), Some((_, index, value))) => save(&textures, index, value, path),
            _ => String::new(),
        };
        report(&mut latencies_us, texture_only, &picture);
    }

    fn open(name: &str, deadline: Instant) -> (FrameReader, SharedTextures) {
        loop {
            if let Ok(mut reader) = FrameReader::open(name)
                && let Some(block) = reader.textures()
            {
                reader
                    .register(true)
                    .expect("register as a texture consumer");
                let textures = SharedTextures::open(name, block.adapter_luid, block.count)
                    .expect("open the ring's textures");
                return (reader, textures);
            }
            if Instant::now() >= deadline {
                println!("{{\"error\": \"no texture ring {name}\"}}");
                std::process::exit(1);
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    fn save(textures: &SharedTextures, index: usize, value: u64, path: &str) -> String {
        match textures.read(index, value) {
            Ok((width, height, pixels)) => {
                std::fs::write(path, bmp(width, height, &pixels)).expect("write the picture");
                format!("{width}x{height}")
            }
            Err(problem) => problem,
        }
    }

    fn report(latencies_us: &mut [u64], texture_only: u64, picture: &str) {
        latencies_us.sort_unstable();
        let at = |q: f64| {
            latencies_us
                .get(((latencies_us.len() as f64 - 1.0) * q).round() as usize)
                .copied()
                .unwrap_or(0) as f64
                / 1000.0
        };
        println!(
            "{{\"frames\": {}, \"texture_only\": {texture_only}, \"latency_ms\": {{\"p50\": {:.2}, \"p95\": {:.2}, \
             \"max\": {:.2}}}, \"picture\": \"{picture}\"}}",
            latencies_us.len(),
            at(0.5),
            at(0.95),
            at(1.0)
        );
    }

    /// A bottom-up 32-bit BMP of packed BGRX rows.
    fn bmp(width: u32, height: u32, pixels: &[u8]) -> Vec<u8> {
        let row = width as usize * 4;
        let size = row * height as usize;
        let mut out = Vec::with_capacity(54 + size);
        out.extend_from_slice(b"BM");
        out.extend_from_slice(&((54 + size) as u32).to_le_bytes());
        out.extend_from_slice(&[0; 4]);
        out.extend_from_slice(&54u32.to_le_bytes());
        out.extend_from_slice(&40u32.to_le_bytes());
        out.extend_from_slice(&width.to_le_bytes());
        out.extend_from_slice(&height.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&32u16.to_le_bytes());
        out.extend_from_slice(&[0; 24]);
        for line in (0..height as usize).rev() {
            out.extend_from_slice(&pixels[line * row..line * row + row]);
        }
        out
    }
}
