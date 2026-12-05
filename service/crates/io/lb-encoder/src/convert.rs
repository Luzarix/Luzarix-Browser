//! The ring's pixels (`XR24`: bytes B, G, R, X) into NV12 — a Y plane, then U and V interleaved at half resolution —
//! in BT.601 limited range, as H.264 encoders expect. Chroma is the average of each 2 × 2 block. Large frames are
//! converted in horizontal bands on several threads (a 1080p frame takes ~9 ms on one core of the owner's PC).

/// Frames with fewer pixels stay on the calling thread.
const BANDS_FROM_PIXELS: usize = 640 * 480;
/// Most bands (threads) per frame.
const MAX_BANDS: usize = 4;

/// Converts the top-left `width` × `height` pixels (both even) of `bgrx` (`stride` bytes a row) into `out`.
pub fn bgrx_to_nv12(bgrx: &[u8], width: usize, height: usize, stride: usize, out: &mut Vec<u8>) {
    out.resize(width * height * 3 / 2, 0);
    let (luma, chroma) = out.split_at_mut(width * height);
    let pairs = height / 2;
    let bands = if width * height < BANDS_FROM_PIXELS {
        1
    } else {
        std::thread::available_parallelism().map_or(1, |n| n.get().min(MAX_BANDS))
    };
    let pairs_per_band = pairs.div_ceil(bands).max(1);
    let parts = luma
        .chunks_mut(2 * width * pairs_per_band)
        .zip(chroma.chunks_mut(width * pairs_per_band));
    std::thread::scope(|scope| {
        for (band, (luma, chroma)) in parts.enumerate() {
            let source = &bgrx[2 * band * pairs_per_band * stride..];
            if bands == 1 {
                convert_band(source, width, stride, luma, chroma);
            } else {
                scope.spawn(move || convert_band(source, width, stride, luma, chroma));
            }
        }
    });
}

/// Converts the row pairs of one band: `luma` holds two rows of `width` per pair, `chroma` one.
fn convert_band(bgrx: &[u8], width: usize, stride: usize, luma: &mut [u8], chroma: &mut [u8]) {
    let rows = luma
        .chunks_exact_mut(2 * width)
        .zip(chroma.chunks_exact_mut(width));
    for (pair, (luma_rows, uv)) in rows.enumerate() {
        let top = &bgrx[2 * pair * stride..][..width * 4];
        let bottom = &bgrx[(2 * pair + 1) * stride..][..width * 4];
        let (luma_top, luma_bottom) = luma_rows.split_at_mut(width);
        let blocks = top
            .as_chunks::<8>()
            .0
            .iter()
            .zip(bottom.as_chunks::<8>().0)
            .zip(
                luma_top
                    .as_chunks_mut::<2>()
                    .0
                    .iter_mut()
                    .zip(luma_bottom.as_chunks_mut::<2>().0),
            )
            .zip(uv.as_chunks_mut::<2>().0);
        for (((above, below), (y_above, y_below)), uv) in blocks {
            let pixels = [&above[..4], &above[4..], &below[..4], &below[4..]];
            y_above[0] = luma_of(pixels[0]);
            y_above[1] = luma_of(pixels[1]);
            y_below[0] = luma_of(pixels[2]);
            y_below[1] = luma_of(pixels[3]);
            let (mut b, mut g, mut r) = (0i32, 0i32, 0i32);
            for pixel in pixels {
                b += i32::from(pixel[0]);
                g += i32::from(pixel[1]);
                r += i32::from(pixel[2]);
            }
            uv[0] = (((-38 * r - 74 * g + 112 * b + 512) >> 10) + 128) as u8;
            uv[1] = (((112 * r - 94 * g - 18 * b + 512) >> 10) + 128) as u8;
        }
    }
}

fn luma_of(pixel: &[u8]) -> u8 {
    let (b, g, r) = (
        i32::from(pixel[0]),
        i32::from(pixel[1]),
        i32::from(pixel[2]),
    );
    (((66 * r + 129 * g + 25 * b + 128) >> 8) + 16) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    fn convert(pixel: [u8; 4]) -> Vec<u8> {
        let mut out = Vec::new();
        bgrx_to_nv12(&pixel.repeat(4), 2, 2, 8, &mut out);
        out
    }

    #[test]
    fn white_black_and_red_convert_to_studio_range() {
        assert_eq!(convert([255; 4]), [235, 235, 235, 235, 128, 128]);
        assert_eq!(convert([0; 4]), [16, 16, 16, 16, 128, 128]);
        let red = convert([0, 0, 255, 0]);
        assert_eq!(
            (red[0], red[4], red[5]),
            (82, 90, 240),
            "BT.601 red: Y 82, U 90, V 240"
        );
    }

    #[test]
    fn rows_follow_the_stride_and_chroma_is_averaged() {
        // 2 × 2 picture in rows of 12 bytes: black and white on top, white and black below.
        let mut bgrx = vec![9u8; 24];
        bgrx[..8].copy_from_slice(&[0, 0, 0, 0, 255, 255, 255, 0]);
        bgrx[12..20].copy_from_slice(&[255, 255, 255, 0, 0, 0, 0, 0]);
        let mut out = Vec::new();
        bgrx_to_nv12(&bgrx, 2, 2, 12, &mut out);
        assert_eq!(out, [16, 235, 235, 16, 128, 128]);
    }

    #[test]
    fn bands_give_the_same_picture_as_one_pass() {
        // A gradient frame large enough for bands; compared with the band function run over the whole frame.
        let (width, height) = (1280usize, 720usize);
        let bgrx: Vec<u8> = (0..width * height * 4)
            .map(|i| (i * 7 % 251) as u8)
            .collect();
        let mut banded = Vec::new();
        bgrx_to_nv12(&bgrx, width, height, width * 4, &mut banded);
        let mut whole = vec![0u8; width * height * 3 / 2];
        let (luma, chroma) = whole.split_at_mut(width * height);
        convert_band(&bgrx, width, width * 4, luma, chroma);
        assert_eq!(banded, whole);
    }
}
