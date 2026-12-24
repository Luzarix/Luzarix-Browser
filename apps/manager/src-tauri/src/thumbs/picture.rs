//! The newest frame of a ring as the grid draws it: width, height (u32), the ring's frame count (u64), all little
//! endian, then the page's viewport as RGBA.

use lb_frames::{Frame, FrameError, FrameReader};

/// The picture of `ring`, empty when nothing was published after `seen`.
pub(super) fn read(ring: &str, seen: u64) -> Result<Vec<u8>, FrameError> {
    let reader = FrameReader::open(ring)?;
    let published = reader.published();
    if published == seen {
        return Ok(Vec::new());
    }
    let mut pixels = Vec::new();
    Ok(reader
        .read(&mut pixels)
        .map_or_else(Vec::new, |frame| encode(&frame, &pixels, published)))
}

fn encode(frame: &Frame, pixels: &[u8], published: u64) -> Vec<u8> {
    let content = &frame.content;
    let width = content.width.min(frame.width.saturating_sub(content.x));
    let height = content.height.min(frame.height.saturating_sub(content.y));
    let mut out = Vec::with_capacity(16 + width as usize * height as usize * 4);
    out.extend_from_slice(&width.to_le_bytes());
    out.extend_from_slice(&height.to_le_bytes());
    out.extend_from_slice(&published.to_le_bytes());
    for row in content.y..content.y + height {
        let start = row as usize * frame.stride as usize + content.x as usize * 4;
        let line = &pixels[start..start + width as usize * 4];
        for [blue, green, red, _] in line.as_chunks::<4>().0 {
            out.extend_from_slice(&[*red, *green, *blue, 255]);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use lb_frames::{FrameIn, FrameWriter, Rect};

    use super::read;

    #[test]
    fn the_viewport_as_rgba_and_nothing_when_unchanged() {
        let name = format!("Local\\luzarix-browser-thumbs-test-{}", std::process::id());
        let mut writer = FrameWriter::create(&name, 3, 2).expect("ring");
        let pixels: Vec<u8> = (0..6).flat_map(|n| [n, n + 10, n + 20, 0]).collect();
        let frame = FrameIn {
            pixels: &pixels,
            stride: 12,
            dpr_milli: 1000,
            content: Rect {
                x: 0,
                y: 0,
                width: 2,
                height: 2,
            },
            damage: &[],
        };
        writer.publish(&frame).expect("published");

        let bytes = read(&name, 0).expect("picture");
        assert_eq!(bytes[..4], 2u32.to_le_bytes());
        assert_eq!(bytes[4..8], 2u32.to_le_bytes());
        assert_eq!(bytes[8..16], 1u64.to_le_bytes());
        assert_eq!(bytes[16..24], [20, 10, 0, 255, 21, 11, 1, 255]);
        assert_eq!(bytes.len(), 16 + 16);
        assert!(read(&name, 1).expect("unchanged").is_empty());
    }
}
