//! The compression of transfer files: what the writer's levels make, the readers' decoder reads back whole.

use std::io::Read;

use lb_transfer::compress::{SMALL, compress, decompress, level};

/// `size` bytes, half repeated records and half noise, as in a profile's site data.
fn data(size: usize) -> Vec<u8> {
    let mut noise = 0x2545_f491_u32;
    let mut out = Vec::with_capacity(size + 64);
    while out.len() < size {
        if (out.len() >> 16) & 1 == 0 {
            out.extend_from_slice(format!("{{\"id\":{},\"tag\":\"a\"}}", out.len()).as_bytes());
        } else {
            noise ^= noise << 13;
            noise ^= noise >> 17;
            noise ^= noise << 5;
            out.extend_from_slice(&noise.to_le_bytes());
        }
    }
    out.truncate(size);
    out
}

#[test]
fn every_size_is_read_back_whole() {
    let small = usize::try_from(SMALL).expect("size");
    for size in [0, 1, 4096, 300_000, small + 1] {
        let source = data(size);
        let mut packed = Vec::new();
        compress(source.as_slice(), size as u64, &mut packed).expect("compress");
        let mut back = Vec::new();
        decompress(packed.as_slice())
            .expect("zstd")
            .read_to_end(&mut back)
            .expect("read");
        assert!(back == source, "{size} bytes came back different");
        assert!(
            size < 4096 || packed.len() < size * 3 / 4,
            "{size} bytes made {}",
            packed.len()
        );
    }
}

#[test]
fn the_strong_level_is_for_small_archives() {
    assert!(level(SMALL) > level(SMALL + 1));
}
