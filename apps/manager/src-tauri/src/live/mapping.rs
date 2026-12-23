//! From the screen window to the page: a point of the window (stretched over the whole frame) becomes a viewport
//! point in CSS pixels, and each [`ScreenInput`] the `lba/1` input call it stands for.

use lb_api::common::input::{
    DeltaMode, KeyAction, KeyEvent, Modifier, MouseAction, MouseButton, MouseEvent, WheelEvent,
};
use lb_screen::{Button, Modifiers, Point, ScreenInput};

/// What the input needs of the newest frame and of the window that shows it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Geometry {
    /// Frame size, device pixels.
    pub(super) frame: (u32, u32),
    /// The page's viewport inside the frame (x, y, width, height), device pixels; zero width = the whole frame.
    pub(super) content: (u32, u32, u32, u32),
    /// Device pixel ratio × 1000; 0 when the frame carries none.
    pub(super) dpr_milli: u32,
    /// Size of the screen window, physical pixels.
    pub(super) view: (u32, u32),
}

impl Geometry {
    /// The viewport point (CSS pixels) under a point of the window; None before the first frame.
    pub(super) fn page_point(&self, point: Point) -> Option<(f64, f64)> {
        let (frame_w, frame_h) = self.frame;
        let (view_w, view_h) = self.view;
        if frame_w == 0 || frame_h == 0 || view_w == 0 || view_h == 0 {
            return None;
        }
        let device_x = f64::from(point.x) * f64::from(frame_w) / f64::from(view_w);
        let device_y = f64::from(point.y) * f64::from(frame_h) / f64::from(view_h);
        let ratio = if self.dpr_milli == 0 {
            1.0
        } else {
            f64::from(self.dpr_milli) / 1000.0
        };
        let (left, top) = (f64::from(self.content.0), f64::from(self.content.1));
        Some(((device_x - left) / ratio, (device_y - top) / ratio))
    }
}

/// One input call of `lba/1`.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum PageInput {
    /// `input.mouse` with `raw` (the person's own hand needs no humanising).
    Mouse(MouseEvent),
    /// `input.wheel`.
    Wheel(WheelEvent),
    /// `input.key`: the physical key; the profile's layout decides the character.
    Key(KeyEvent),
}

fn modifiers(held: Modifiers) -> Vec<Modifier> {
    [
        (held.alt, Modifier::Alt),
        (held.control, Modifier::Control),
        (held.meta, Modifier::Meta),
        (held.shift, Modifier::Shift),
    ]
    .into_iter()
    .filter_map(|(on, modifier)| on.then_some(modifier))
    .collect()
}

fn button(which: Button) -> MouseButton {
    match which {
        Button::Left => MouseButton::Left,
        Button::Middle => MouseButton::Middle,
        Button::Right => MouseButton::Right,
    }
}

fn mouse(
    action: MouseAction,
    at: (f64, f64),
    which: Button,
    clicks: u8,
    held: Modifiers,
) -> PageInput {
    PageInput::Mouse(MouseEvent {
        action,
        x: at.0,
        y: at.1,
        button: button(which),
        click_count: clicks.clamp(1, 3),
        modifiers: modifiers(held),
    })
}

/// The call a window event stands for; None for pointer events before the first frame.
pub(super) fn page_input(event: &ScreenInput, geometry: &Geometry) -> Option<PageInput> {
    Some(match *event {
        ScreenInput::Move(point, held) => mouse(
            MouseAction::Move,
            geometry.page_point(point)?,
            Button::Left,
            1,
            held,
        ),
        ScreenInput::Down(point, which, clicks, held) => mouse(
            MouseAction::Down,
            geometry.page_point(point)?,
            which,
            clicks,
            held,
        ),
        ScreenInput::Up(point, which, held) => {
            mouse(MouseAction::Up, geometry.page_point(point)?, which, 1, held)
        }
        ScreenInput::Wheel(point, delta_x, delta_y, held) => {
            let (x, y) = geometry.page_point(point)?;
            PageInput::Wheel(WheelEvent {
                x,
                y,
                delta_x,
                delta_y,
                delta_mode: DeltaMode::Pixel,
                modifiers: modifiers(held),
            })
        }
        ScreenInput::Key(down, code, held) => PageInput::Key(KeyEvent {
            action: if down { KeyAction::Down } else { KeyAction::Up },
            code: Some(code.to_string()),
            key: None,
            modifiers: modifiers(held),
            ime: None,
        }),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn geometry() -> Geometry {
        Geometry {
            frame: (2560, 1440),
            content: (0, 0, 2560, 1440),
            dpr_milli: 2000,
            view: (1280, 720),
        }
    }

    #[test]
    fn a_window_point_becomes_a_css_point_of_the_viewport() {
        assert_eq!(
            geometry().page_point(Point { x: 640, y: 360 }),
            Some((640.0, 360.0))
        );
        let shifted = Geometry {
            content: (0, 100, 2560, 1340),
            ..geometry()
        };
        assert_eq!(shifted.page_point(Point { x: 0, y: 50 }), Some((0.0, 0.0)));
        assert_eq!(Geometry::default().page_point(Point { x: 1, y: 1 }), None);
    }

    #[test]
    fn events_become_input_calls_with_their_modifiers() {
        let held = Modifiers {
            shift: true,
            ..Modifiers::default()
        };
        let down = page_input(
            &ScreenInput::Down(Point { x: 10, y: 20 }, Button::Right, 2, held),
            &geometry(),
        );
        let Some(PageInput::Mouse(event)) = down else {
            panic!("a mouse call: {down:?}")
        };
        assert_eq!(
            (event.action, event.button, event.click_count),
            (MouseAction::Down, MouseButton::Right, 2)
        );
        assert_eq!(
            (event.x, event.y, event.modifiers),
            (10.0, 20.0, vec![Modifier::Shift])
        );
        let key = page_input(
            &ScreenInput::Key(false, "KeyA", Modifiers::default()),
            &Geometry::default(),
        );
        let Some(PageInput::Key(event)) = key else {
            panic!("a key call: {key:?}")
        };
        assert_eq!(
            (event.action, event.code.as_deref()),
            (KeyAction::Up, Some("KeyA"))
        );
        assert_eq!(
            page_input(
                &ScreenInput::Move(Point { x: 1, y: 1 }, held),
                &Geometry::default()
            ),
            None
        );
    }
}
