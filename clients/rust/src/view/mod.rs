//! A window that shows a page: from a point of the window (the whole picture stretched over it) to a viewport point
//! of the page in CSS pixels, and from each [`ScreenInput`] to the input call of the API it stands for.

mod forward;
mod input;

use lb_screen::Point;

pub use forward::forward;
pub use input::{PageInput, page_input};

use crate::frames::Frame;

/// What input needs of the newest frame and of the window that shows it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Geometry {
    /// Frame size, device pixels.
    pub frame: (u32, u32),
    /// The page's viewport inside the frame (x, y, width, height), device pixels.
    pub content: (u32, u32, u32, u32),
    /// Device pixel ratio × 1000; 0 when the frame carries none.
    pub dpr_milli: u32,
    /// Size of the window that shows the frame, physical pixels.
    pub view: (u32, u32),
}

impl Geometry {
    /// Takes over what a newly drawn frame says; `view` is the window's business.
    pub fn show(&mut self, frame: &Frame) {
        self.frame = (frame.width, frame.height);
        self.content = (
            frame.content.x,
            frame.content.y,
            frame.content.width,
            frame.content.height,
        );
        self.dpr_milli = frame.dpr_milli;
    }

    /// The viewport point (CSS pixels) under a point of the window; `None` before the first frame.
    pub fn page_point(&self, point: Point) -> Option<(f64, f64)> {
        let (frame_w, frame_h) = self.frame;
        let (view_w, view_h) = self.view;
        if frame_w == 0 || frame_h == 0 || view_w == 0 || view_h == 0 {
            return None;
        }
        let device_x = f64::from(point.x) * f64::from(frame_w) / f64::from(view_w);
        let device_y = f64::from(point.y) * f64::from(frame_h) / f64::from(view_h);
        let ratio = match self.dpr_milli {
            0 => 1.0,
            milli => f64::from(milli) / 1000.0,
        };
        let (left, top) = (f64::from(self.content.0), f64::from(self.content.1));
        Some(((device_x - left) / ratio, (device_y - top) / ratio))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_point_becomes_a_css_point_of_the_viewport() {
        let geometry = Geometry {
            frame: (2560, 1440),
            content: (0, 0, 2560, 1440),
            dpr_milli: 2000,
            view: (1280, 720),
        };
        let centre = Point { x: 640, y: 360 };
        assert_eq!(geometry.page_point(centre), Some((640.0, 360.0)));
        let shifted = Geometry {
            content: (0, 100, 2560, 1340),
            ..geometry
        };
        assert_eq!(shifted.page_point(Point { x: 0, y: 50 }), Some((0.0, 0.0)));
        assert_eq!(Geometry::default().page_point(centre), None);
    }
}
