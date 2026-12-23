//! Where a picture goes in a window that must keep its proportions.

/// The largest rectangle (x, y, width, height) of `content`'s proportions centred in `area`; empty when either has no
/// size.
pub fn fit(content: (u32, u32), area: (u32, u32)) -> (i32, i32, u32, u32) {
    let (content_w, content_h) = (u64::from(content.0), u64::from(content.1));
    let (area_w, area_h) = (u64::from(area.0), u64::from(area.1));
    if content_w == 0 || content_h == 0 || area_w == 0 || area_h == 0 {
        return (0, 0, 0, 0);
    }
    let (width, height) = if area_w * content_h <= area_h * content_w {
        (area_w, area_w * content_h / content_w)
    } else {
        (area_h * content_w / content_h, area_h)
    };
    let centre = |space: u64, used: u64| i32::try_from((space - used) / 2).unwrap_or(0);
    let side = |value: u64| u32::try_from(value).unwrap_or(u32::MAX);
    (
        centre(area_w, width),
        centre(area_h, height),
        side(width),
        side(height),
    )
}

#[cfg(test)]
mod tests {
    use super::fit;

    #[test]
    fn a_picture_keeps_its_proportions_in_the_middle_of_the_area() {
        assert_eq!(fit((640, 360), (1280, 720)), (0, 0, 1280, 720));
        assert_eq!(fit((640, 360), (640, 480)), (0, 60, 640, 360));
        assert_eq!(fit((640, 360), (1000, 360)), (180, 0, 640, 360));
        assert_eq!(fit((0, 360), (640, 480)), (0, 0, 0, 0));
    }
}
