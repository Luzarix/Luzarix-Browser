//! One window event as one input call.

use lb_api::common::input::{
    DeltaMode, KeyAction, KeyEvent, Modifier, MouseAction, MouseButton, MouseEvent, WheelEvent,
};
use lb_api::common::selectors::{PageId, ProfileSelector};
use lb_api::methods::input::key::{InputKey, KeyParams};
use lb_api::methods::input::mouse::{InputMouse, MouseParams};
use lb_api::methods::input::wheel::{InputWheel, WheelParams};
use lb_screen::{Button, Modifiers, ScreenInput};

use super::Geometry;
use crate::{Browser, CallError};

/// One input call of the API.
#[derive(Debug, Clone, PartialEq)]
pub enum PageInput {
    /// `input.mouse` with `raw`: a person's own hand needs no humanising.
    Mouse(MouseEvent),
    /// `input.wheel`.
    Wheel(WheelEvent),
    /// `input.key`: the physical key; the profile's keyboard layout decides the character.
    Key(KeyEvent),
}

impl PageInput {
    /// Makes the call for `page` of `profile` (without `page`: the active one).
    pub async fn send(
        self,
        browser: &Browser,
        profile: &ProfileSelector,
        page: Option<&PageId>,
    ) -> Result<(), CallError> {
        let (profile, page) = (profile.clone(), page.cloned());
        match self {
            Self::Mouse(event) => {
                let params = MouseParams {
                    profile,
                    page,
                    event,
                    raw: true,
                };
                browser.call::<InputMouse>(&params).await.map(drop)
            }
            Self::Wheel(event) => {
                let params = WheelParams {
                    profile,
                    page,
                    event,
                };
                browser.call::<InputWheel>(&params).await.map(drop)
            }
            Self::Key(event) => {
                let params = KeyParams {
                    profile,
                    page,
                    event,
                };
                browser.call::<InputKey>(&params).await.map(drop)
            }
        }
    }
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

fn mouse(
    action: MouseAction,
    (x, y): (f64, f64),
    which: Button,
    clicks: u8,
    held: Modifiers,
) -> PageInput {
    PageInput::Mouse(MouseEvent {
        action,
        x,
        y,
        button: match which {
            Button::Left => MouseButton::Left,
            Button::Middle => MouseButton::Middle,
            Button::Right => MouseButton::Right,
        },
        click_count: clicks.clamp(1, 3),
        modifiers: modifiers(held),
    })
}

/// The call a window event stands for; `None` for a pointer event before the first frame.
pub fn page_input(event: &ScreenInput, geometry: &Geometry) -> Option<PageInput> {
    let at = |point| geometry.page_point(point);
    Some(match *event {
        ScreenInput::Move(point, held) => {
            mouse(MouseAction::Move, at(point)?, Button::Left, 1, held)
        }
        ScreenInput::Down(point, which, clicks, held) => {
            mouse(MouseAction::Down, at(point)?, which, clicks, held)
        }
        ScreenInput::Up(point, which, held) => mouse(MouseAction::Up, at(point)?, which, 1, held),
        ScreenInput::Wheel(point, delta_x, delta_y, held) => {
            let (x, y) = at(point)?;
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
    use lb_screen::Point;

    use super::*;

    #[test]
    fn events_become_input_calls_with_their_modifiers() {
        let geometry = Geometry {
            frame: (640, 360),
            content: (0, 0, 640, 360),
            dpr_milli: 1000,
            view: (640, 360),
        };
        let held = Modifiers {
            shift: true,
            ..Modifiers::default()
        };
        let pressed = ScreenInput::Down(Point { x: 10, y: 20 }, Button::Right, 2, held);
        let Some(PageInput::Mouse(event)) = page_input(&pressed, &geometry) else {
            panic!("not a mouse call")
        };
        assert_eq!(
            (event.action, event.button, event.click_count),
            (MouseAction::Down, MouseButton::Right, 2)
        );
        assert_eq!(
            (event.x, event.y, event.modifiers),
            (10.0, 20.0, vec![Modifier::Shift])
        );
        // A key needs no frame; a pointer event does.
        let released = ScreenInput::Key(false, "KeyA", Modifiers::default());
        let Some(PageInput::Key(event)) = page_input(&released, &Geometry::default()) else {
            panic!("not a key call")
        };
        assert_eq!(
            (event.action, event.code.as_deref()),
            (KeyAction::Up, Some("KeyA"))
        );
        let moved = ScreenInput::Move(Point { x: 1, y: 1 }, held);
        assert_eq!(page_input(&moved, &Geometry::default()), None);
    }
}
